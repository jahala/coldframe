//! Whether the runners on this Mac are healthy, decided from what the edge read of each
//! runner's folder and from the programs that are running.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use serde_json::{Value, json};

use crate::programs::runs;

const DAY: u64 = 24 * 60 * 60;
/// Prune runs daily, so a second missed day means its schedule stopped.
const PRUNE_AGE: u64 = 2 * DAY;

/// What the edge read of one runner's folder.
pub struct Folder {
    pub name: String,
    /// The folder's path with links resolved, as a program started from it shows it.
    pub path: String,
    /// The files, or why they could not be read.
    pub files: Result<Files, String>,
}

pub struct Files {
    /// `.runner`, which GitHub's runner writes when it is registered.
    pub registration: Option<String>,
    pub env: String,
    /// `bin/Runner.Listener.deps.json`, which names the runner's version.
    pub manifest: String,
    /// The end of the newest log.
    pub log: Option<String>,
    /// Counted only when asked for.
    pub disk_bytes: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Busy,
    /// No listener is running. Holds the last error in the runner's log.
    Stopped(Option<String>),
    NotRegistered,
}

struct Runner {
    repository: Option<String>,
    state: State,
    hooks: Vec<String>,
    version: String,
    disk_bytes: Option<u64>,
}

/// One runner by its folder's name: what is known of it, or why it could not be read.
struct Entry {
    name: String,
    runner: Result<Runner, String>,
}

/// How the latest prune ended.
pub struct LastPrune {
    /// When, in seconds since 1970.
    pub at: u64,
    pub problem: Option<String>,
}

impl LastPrune {
    pub fn to_json(&self) -> String {
        json!({ "at": self.at, "problem": self.problem }).to_string()
    }

    pub fn from_json(text: &str) -> Result<LastPrune, String> {
        let json: Value = serde_json::from_str(text).map_err(|e| format!("prune.json: {e}"))?;
        Ok(LastPrune {
            at: json["at"].as_u64().ok_or("prune.json: it names no time")?,
            problem: json["problem"].as_str().map(str::to_owned),
        })
    }
}

pub struct Report {
    entries: Vec<Entry>,
    /// What is wrong with the last prune, if anything.
    prune: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Healthy,
    NotHealthy,
    /// Something could not be read, so neither of the others is known to be true.
    CannotTell,
}

/// `now` is in seconds since 1970. With no prune yet there is nothing to be wrong with it.
pub fn report(
    folders: Vec<Folder>,
    programs: &[String],
    last_prune: Option<LastPrune>,
    now: u64,
) -> Report {
    let entries = folders.into_iter().map(|folder| Entry {
        runner: folder
            .files
            .and_then(|files| runner(&folder.path, files, programs)),
        name: folder.name,
    });
    Report {
        entries: entries.collect(),
        prune: last_prune.and_then(|last| prune_problem(&last, now)),
    }
}

fn prune_problem(last: &LastPrune, now: u64) -> Option<String> {
    let age = now.saturating_sub(last.at);
    match &last.problem {
        Some(problem) => Some(format!("the last prune failed. {problem}")),
        None if age > PRUNE_AGE => Some(format!("the last prune was {} days ago.", age / DAY)),
        None => None,
    }
}

/// What a notification says: the first line of an unhealthy report, or why there is no report.
/// A healthy one is not worth a notification.
pub fn notice(read: &Result<Report, String>) -> Option<String> {
    let report = match read {
        Ok(report) => report,
        Err(why) => return Some(format!("Cannot tell: {why}")),
    };
    match report.verdict() {
        Verdict::Healthy => None,
        Verdict::NotHealthy | Verdict::CannotTell => {
            report.to_string().lines().next().map(str::to_owned)
        }
    }
}

fn runner(path: &str, files: Files, programs: &[String]) -> Result<Runner, String> {
    let repository = files.registration.as_deref().map(repository).transpose()?;
    let state = match (&repository, runs(path, "Runner.Listener", programs)) {
        (None, _) => State::NotRegistered,
        (Some(_), false) => State::Stopped(files.log.as_deref().and_then(last_error)),
        (Some(_), true) if runs(path, "Runner.Worker", programs) => State::Busy,
        (Some(_), true) => State::Idle,
    };
    Ok(Runner {
        repository,
        state,
        hooks: hooks(&files.env),
        version: version(&files.manifest)?,
        disk_bytes: files.disk_bytes,
    })
}

/// The repository in `.runner`, as `owner/name`. The file starts with a byte-order mark.
fn repository(registration: &str) -> Result<String, String> {
    let text = registration.trim_start_matches('\u{feff}');
    let json: Value = serde_json::from_str(text).map_err(|e| format!(".runner: {e}"))?;
    let url = json["gitHubUrl"]
        .as_str()
        .ok_or(".runner: it names no gitHubUrl")?;
    Ok(url
        .strip_prefix("https://github.com/")
        .unwrap_or(url)
        .to_owned())
}

fn version(manifest: &str) -> Result<String, String> {
    const FILE: &str = "bin/Runner.Listener.deps.json";
    let json: Value = serde_json::from_str(manifest).map_err(|e| format!("{FILE}: {e}"))?;
    json["libraries"]
        .as_object()
        .and_then(|all| {
            all.keys()
                .find_map(|name| name.strip_prefix("Runner.Listener/"))
        })
        .map(str::to_owned)
        .ok_or_else(|| format!("{FILE}: it names no version"))
}

/// The file names of the hooks in `.env`. Nothing else in that file is looked at.
fn hooks(env: &str) -> Vec<String> {
    env.lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(key, _)| {
            [
                "ACTIONS_RUNNER_HOOK_JOB_STARTED",
                "ACTIONS_RUNNER_HOOK_JOB_COMPLETED",
            ]
            .contains(key)
        })
        .filter_map(|(_, path)| path.trim().rsplit('/').next())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

fn last_error(log: &str) -> Option<String> {
    log.lines()
        .rev()
        .find_map(|line| line.split_once("WRITE ERROR: "))
        .map(|(_, error)| error.trim().to_owned())
}

impl Report {
    pub fn verdict(&self) -> Verdict {
        if self.unread() > 0 {
            Verdict::CannotTell
        } else if self.count(online) < self.entries.len() || self.prune.is_some() {
            Verdict::NotHealthy
        } else {
            Verdict::Healthy
        }
    }

    fn unread(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.runner.is_err())
            .count()
    }

    fn count(&self, is: impl Fn(&State) -> bool) -> usize {
        let read = self
            .entries
            .iter()
            .filter_map(|entry| entry.runner.as_ref().ok());
        read.filter(|runner| is(&runner.state)).count()
    }
}

fn online(state: &State) -> bool {
    matches!(state, State::Idle | State::Busy)
}

/// The verdict, a table of the runners, then a line for each one that needs attention.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = self.entries.len();
        match self.verdict() {
            Verdict::Healthy if all == 0 => {
                return write!(f, "Healthy: there are no runners here.");
            }
            Verdict::Healthy => {
                let busy = self.count(|state| *state == State::Busy);
                write!(
                    f,
                    "Healthy: all {all} runners are online, {busy} of them busy."
                )?;
            }
            Verdict::NotHealthy => {
                let off = all - self.count(online);
                let runners = (off > 0).then(|| format!("{off} of {all} runners not online."));
                let wrong: Vec<String> = runners.into_iter().chain(self.prune.clone()).collect();
                write!(f, "Not healthy: {}", wrong.join(" Also, "))?;
            }
            Verdict::CannotTell => {
                let unread = self.unread();
                write!(
                    f,
                    "Cannot tell: {unread} of {all} runner folders could not be read."
                )?;
            }
        }
        if all > 0 {
            write!(f, "\n\n{}", table(&self.rows()))?;
        }
        let problems: Vec<String> = self.entries.iter().filter_map(problem).collect();
        if !problems.is_empty() {
            write!(f, "\n\n{}", problems.join("\n"))?;
        }
        Ok(())
    }
}

impl Report {
    fn rows(&self) -> Vec<[String; 6]> {
        let counted = |entry: &Entry| matches!(&entry.runner, Ok(r) if r.disk_bytes.is_some());
        let disk = if self.entries.iter().any(counted) {
            "DISK"
        } else {
            ""
        };
        let head = ["RUNNER", "REPOSITORY", "STATE", "HOOKS", "VERSION", disk];
        let runners = self.entries.iter().filter_map(|entry| {
            let runner = entry.runner.as_ref().ok()?;
            let or_none = |text: String| if text.is_empty() { "none".into() } else { text };
            Some([
                entry.name.clone(),
                or_none(runner.repository.clone().unwrap_or_default()),
                label(&runner.state).to_string(),
                or_none(runner.hooks.join(",")),
                runner.version.clone(),
                runner.disk_bytes.map(size).unwrap_or_default(),
            ])
        });
        core::iter::once(head.map(str::to_owned))
            .chain(runners)
            .collect()
    }
}

fn label(state: &State) -> &'static str {
    match state {
        State::Idle => "idle",
        State::Busy => "busy",
        State::Stopped(_) => "stopped",
        State::NotRegistered => "unregistered",
    }
}

/// What to know about a runner that is not online.
fn problem(entry: &Entry) -> Option<String> {
    let name = &entry.name;
    match &entry.runner {
        Err(why) => Some(format!("{name} could not be read: {why}")),
        Ok(runner) => match &runner.state {
            State::Idle | State::Busy => None,
            State::Stopped(None) => Some(format!("{name} stopped. Its log holds no error.")),
            State::Stopped(Some(error)) => Some(format!(
                "{name} stopped. The last error in its log: {error}"
            )),
            State::NotRegistered => Some(format!(
                "{name} is not registered with GitHub, so no job can reach it."
            )),
        },
    }
}

/// Columns as wide as their widest cell, with no space at a line's end.
fn table<const N: usize>(rows: &[[String; N]]) -> String {
    let mut widths = [0; N];
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = cell.chars().count().max(*width);
        }
    }
    let lines = rows.iter().map(|row| {
        let cells = row
            .iter()
            .zip(widths)
            .map(|(cell, width)| format!("{cell:width$}"));
        let line = cells.collect::<Vec<_>>().join("  ");
        line.trim_end().to_owned()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// A size as Finder counts it: 1 MB is a million bytes.
fn size(bytes: u64) -> String {
    let megabytes = (bytes + 500_000) / 1_000_000;
    if megabytes < 1000 {
        format!("{megabytes} MB")
    } else {
        format!("{}.{} GB", megabytes / 1000, megabytes % 1000 / 100)
    }
}
