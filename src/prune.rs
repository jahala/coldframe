//! Which of a runner's files have outlived their use. Only files GitHub's runner made, by the
//! names it gives them, are ever chosen (AGENTS.md, guardrail 2).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::programs::{runs, runs_from};

const DAY: u64 = 24 * 60 * 60;
const LOG_AGE: u64 = 7 * DAY;
/// An update younger than this may still be under way.
const UPDATE_AGE: u64 = DAY;

/// One runner's folder, with what the edge found where the runner leaves things behind.
pub struct Folder {
    pub name: String,
    pub path: String,
    pub found: Result<Found, String>,
}

pub struct Found {
    /// Everything directly in the folder, in `_diag`, and `_work/_update`.
    pub files: Vec<File>,
    /// The names `bin` and `externals` link to. Each is a real folder until the runner first
    /// updates itself, and then nothing beside it is superseded.
    pub linked: Vec<String>,
}

pub struct File {
    /// The path inside the runner's folder.
    pub path: String,
    /// When it was last written, in seconds since 1970.
    pub written: u64,
}

/// What to do with one runner.
pub struct Plan {
    pub name: String,
    pub path: String,
    pub step: Step,
}

pub enum Step {
    Move(Vec<Item>),
    Busy,
    Unread(String),
}

/// One file or folder to move, and why.
pub struct Item {
    pub path: String,
    pub why: &'static str,
}

/// `now` is in seconds since 1970.
pub fn plan(folders: Vec<Folder>, programs: &[String], now: u64) -> Vec<Plan> {
    let plans = folders.into_iter().map(|folder| {
        let step = match folder.found {
            Err(why) => Step::Unread(why),
            Ok(_) if is_busy(&folder.path, programs) => Step::Busy,
            Ok(found) => Step::Move(outlived(&folder.path, &found, programs, now)),
        };
        Plan {
            name: folder.name,
            path: folder.path,
            step,
        }
    });
    plans.collect()
}

/// Whether a runner is running a job.
pub fn is_busy(folder: &str, programs: &[String]) -> bool {
    runs(folder, "Runner.Worker", programs)
}

fn outlived(folder: &str, found: &Found, programs: &[String], now: u64) -> Vec<Item> {
    // Status reads why a runner stopped from its newest log, however old that is.
    let newest = found.files.iter().map(|file| file.path.as_str());
    let newest = newest.filter(|path| path.starts_with("_diag/Runner_") && is_log(path));
    let newest = newest.max();
    let chosen = found.files.iter().filter_map(|file| {
        let path = file.path.as_str();
        let age = now.saturating_sub(file.written);
        let why = if is_log(path) && age > LOG_AGE && Some(path) != newest {
            "a log last written more than 7 days ago"
        } else if path == "_work/_update" && age > UPDATE_AGE {
            "left over from an update"
        } else if is_superseded(path, &found.linked)
            && !runs_from(&format!("{folder}/{path}"), programs)
        {
            "an older version of the runner"
        } else {
            return None;
        };
        Some(Item {
            path: path.to_owned(),
            why,
        })
    });
    let mut chosen: Vec<Item> = chosen.collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    chosen
}

/// Whether a path is a log GitHub's runner wrote, as `_diag/Worker_20261201-080100-utc.log`.
fn is_log(path: &str) -> bool {
    let Some(name) = path.strip_prefix("_diag/") else {
        return false;
    };
    let stamp = ["Runner_", "Worker_", "SelfUpdate-"]
        .iter()
        .find_map(|kind| name.strip_prefix(kind));
    let Some((date, rest)) = stamp.and_then(|stamp| stamp.split_once('-')) else {
        return false;
    };
    let Some((time, kind)) = rest.split_at_checked(6) else {
        return false;
    };
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    date.len() == 8
        && digits(date)
        && digits(time)
        && ["-utc.log", ".log", ".log.succeed", ".log.failed"].contains(&kind)
}

/// Whether a folder, as `bin.2.337.0`, holds an older version than the one its link names. A
/// newer one is an update on its way in.
fn is_superseded(path: &str, linked: &[String]) -> bool {
    let Some((kind, version)) = versioned(path) else {
        return false;
    };
    let mut current = linked.iter().filter_map(|name| versioned(name));
    current.any(|(of, now)| of == kind && version < now)
}

fn versioned(name: &str) -> Option<(&str, [u32; 3])> {
    let (kind, version) = name.split_once('.')?;
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let version = [parts.next()??, parts.next()??, parts.next()??];
    (["bin", "externals"].contains(&kind) && parts.next().is_none()).then_some((kind, version))
}

/// What a dry run would move, by path.
pub fn listing(plans: &[Plan]) -> String {
    let runners = plans.iter().filter_map(|plan| match &plan.step {
        Step::Move(items) if items.is_empty() => None,
        Step::Move(items) => {
            let lines = items
                .iter()
                .map(|item| format!("\n  {}  {}", item.path, item.why));
            Some(format!("{}{}", plan.name, lines.collect::<String>()))
        }
        _ => note(plan),
    });
    let text = runners.collect::<Vec<_>>().join("\n");
    if text.is_empty() {
        "Nothing to move.".to_owned()
    } else {
        text
    }
}

/// What a prune did: how many files and folders of each runner it moved, into the folder `bin`
/// in the Trash, and which runners it left alone. With no `bin`, the Trash did not take them.
pub fn summary(plans: &[Plan], moved: &[(String, usize)], bin: Option<&str>) -> String {
    let busy = plans.iter().filter(|p| matches!(p.step, Step::Busy));
    let moves = moved
        .iter()
        .map(|(name, count)| format!("{name}: {count} moved"));
    let mut lines: Vec<String> = busy.filter_map(note).chain(moves).collect();
    lines.push(match bin {
        _ if moved.is_empty() => "Nothing to move.".to_owned(),
        Some(bin) => format!("Everything moved is in the Trash, in \"{bin}\"."),
        None => "What was moved waits for the next prune to take it to the Trash.".to_owned(),
    });
    lines.join("\n")
}

/// The runners that could not be read, and why.
pub fn unread(plans: &[Plan]) -> Vec<String> {
    let unread = plans.iter().filter(|p| matches!(p.step, Step::Unread(_)));
    unread.filter_map(note).collect()
}

fn note(plan: &Plan) -> Option<String> {
    match &plan.step {
        Step::Move(_) => None,
        Step::Busy => Some(format!("{} is busy, left alone", plan.name)),
        Step::Unread(why) => Some(format!("{} could not be read: {why}", plan.name)),
    }
}
