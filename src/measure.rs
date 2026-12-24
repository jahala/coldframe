//! How long CI jobs queued and ran on this Mac, worked out from GitHub's job records.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use serde_json::Value;

use crate::date;
use crate::table::table;

const MINUTE: u64 = 60;

/// One job that asked for a runner of the owner's. Times are in seconds since 1970.
pub struct Job {
    pub repository: String,
    pub name: String,
    pub queued: u64,
    /// `None` when no runner has taken it.
    pub started: Option<u64>,
    /// `None` while it queues or runs.
    pub ended: Option<u64>,
    pub steps: Vec<Step>,
}

/// A step a job finished, and how long it took in seconds.
pub struct Step {
    pub name: String,
    pub took: u64,
}

/// What the report shows besides one row for each repository.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// A row for each job's name within its repository.
    pub by_job: bool,
    /// Every minute in which a job queued or ran.
    pub every_minute: bool,
    /// The time spent in the steps whose name holds this text.
    pub step: Option<String>,
}

/// The time measured, in seconds since 1970, `to` left out.
pub struct Window {
    pub from: u64,
    pub to: u64,
}

/// A minute in which a job queued or ran.
pub struct Minute {
    /// Its start, in seconds since 1970.
    pub at: u64,
    /// The most jobs that queued at once within it, and the most that ran.
    pub queued: usize,
    pub running: usize,
}

/// The runs in one page of GitHub's list, and how many runs the whole list holds.
pub fn runs(page: &str) -> Result<(u64, Vec<u64>), String> {
    let (total, runs) = listed(page, "workflow_runs")?;
    let ids = runs.iter().map(|run| run["id"].as_u64());
    let ids: Option<Vec<u64>> = ids.collect();
    Ok((total, ids.ok_or("GitHub's list of runs: a run has no id")?))
}

/// The jobs in one page of a run's jobs that waited for a runner of the owner's, and how many
/// jobs of any kind the whole list holds.
pub fn jobs(page: &str, repository: &str) -> Result<(u64, Vec<Job>), String> {
    let (total, records) = listed(page, "jobs")?;
    let read = records.iter().filter_map(|record| {
        let ours = record["labels"].as_array()?;
        let ours = ours.iter().any(|label| label == "self-hosted");
        (ours && record["conclusion"] != "skipped").then(|| job(record, repository))
    });
    let read: Result<Vec<Option<Job>>, String> = read.collect();
    Ok((total, read?.into_iter().flatten().collect()))
}

fn listed(page: &str, what: &str) -> Result<(u64, Vec<Value>), String> {
    let mut json: Value =
        serde_json::from_str(page).map_err(|e| format!("GitHub's list of {what}: {e}"))?;
    let total = json["total_count"].as_u64();
    match (total, json.get_mut(what).map(Value::take)) {
        (Some(total), Some(Value::Array(items))) => Ok((total, items)),
        _ => Err(format!("GitHub's list of {what}: it is not a list")),
    }
}

/// `None` for a copy. When someone runs a run's failed jobs again, GitHub copies the ones that
/// passed into the new attempt, created now but started when they first ran.
fn job(record: &Value, repository: &str) -> Result<Option<Job>, String> {
    let queued = time(record, "created_at")?.ok_or("a job has no created_at")?;
    // GitHub names a start for a job no runner took: the time it was created.
    let taken = record["runner_name"]
        .as_str()
        .is_some_and(|n| !n.is_empty());
    let started = time(record, "started_at")?.filter(|_| taken);
    if started.is_some_and(|started| started < queued) {
        return Ok(None);
    }
    Ok(Some(Job {
        repository: repository.to_owned(),
        name: record["name"].as_str().unwrap_or("unnamed").to_owned(),
        queued,
        started,
        ended: time(record, "completed_at")?,
        steps: steps(record)?,
    }))
}

fn steps(job: &Value) -> Result<Vec<Step>, String> {
    let mut finished = Vec::new();
    for step in job["steps"].as_array().into_iter().flatten() {
        let times = (time(step, "started_at")?, time(step, "completed_at")?);
        if let (Some(started), Some(ended)) = times {
            finished.push(Step {
                name: step["name"].as_str().unwrap_or("unnamed").to_owned(),
                took: ended.saturating_sub(started),
            });
        }
    }
    Ok(finished)
}

/// `None` for a time GitHub has not set yet.
fn time(record: &Value, field: &str) -> Result<Option<u64>, String> {
    match &record[field] {
        Value::Null => Ok(None),
        text => match text.as_str().and_then(date::parse) {
            None => Err(format!("a job's {field} is not a time: {text}")),
            read => Ok(read),
        },
    }
}

impl Job {
    /// From when to when it queued. A job no runner took queued until it was cancelled, or
    /// still does.
    fn queue(&self, now: u64) -> (u64, u64) {
        let until = self.started.or(self.ended).unwrap_or(now);
        (self.queued, until.max(self.queued))
    }

    fn run(&self, now: u64) -> Option<(u64, u64)> {
        let started = self.started?;
        Some((started, self.ended.unwrap_or(now).max(started)))
    }

    /// `None` when it finished no step of that name.
    fn in_step(&self, text: &str) -> Option<u64> {
        let named = self.steps.iter().filter(|step| step.name.contains(text));
        named.map(|step| step.took).reduce(|all, took| all + took)
    }
}

/// Every minute of the window in which a job queued or ran, in order.
pub fn timeline(jobs: &[Job], window: &Window) -> Vec<Minute> {
    let queued = at_once(jobs.iter().map(|job| job.queue(window.to)), window);
    let running = at_once(jobs.iter().filter_map(|job| job.run(window.to)), window);
    let either: BTreeSet<u64> = queued.keys().chain(running.keys()).copied().collect();
    let most = |all: &BTreeMap<u64, usize>, at| all.get(&at).copied().unwrap_or(0);
    let minute = |at| Minute {
        at: at * MINUTE,
        queued: most(&queued, at),
        running: most(&running, at),
    };
    either.into_iter().map(minute).collect()
}

/// The most spans that overlap within each minute. A minute none of them touches is left out.
fn at_once(spans: impl Iterator<Item = (u64, u64)>, window: &Window) -> BTreeMap<u64, usize> {
    // How many spans begin and end at each second. One that ends as another begins does not
    // overlap it.
    let mut changes: BTreeMap<u64, (usize, usize)> = BTreeMap::new();
    for (from, to) in spans {
        let (from, to) = (from.max(window.from), to.min(window.to));
        if from < to {
            changes.entry(from).or_default().0 += 1;
            changes.entry(to).or_default().1 += 1;
        }
    }
    let mut most = BTreeMap::new();
    let mut open = 0;
    let ends = changes.keys().skip(1).copied();
    for ((&from, &(begin, end)), to) in changes.iter().zip(ends) {
        open = open + begin - end;
        if open > 0 {
            for minute in from / MINUTE..=(to - 1) / MINUTE {
                let so_far = most.entry(minute).or_insert(0);
                *so_far = open.max(*so_far);
            }
        }
    }
    most
}

/// The median, the time nine in ten stayed within, and the longest, in seconds.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Spread {
    pub median: u64,
    pub ninety: u64,
    pub longest: u64,
}

impl Spread {
    /// `None` when there is nothing to spread.
    pub fn of(mut times: Vec<u64>) -> Option<Spread> {
        times.sort_unstable();
        // The nearest rank: the smallest time that at least this share of them stay within.
        let within = |percent: usize| {
            let rank = (times.len() * percent).div_ceil(100);
            times.get(rank.checked_sub(1)?).copied()
        };
        Some(Spread {
            median: within(50)?,
            ninety: within(90)?,
            longest: within(100)?,
        })
    }
}

/// The jobs of one repository, or of one name within it.
pub struct Row {
    pub repository: String,
    pub job: Option<String>,
    pub jobs: usize,
    pub queued: Option<Spread>,
    pub ran: Option<Spread>,
    /// The time in the step asked for, of the jobs that have one.
    pub in_step: Option<Spread>,
}

pub struct Report {
    window: Window,
    pub rows: Vec<Row>,
    pub minutes: Vec<Minute>,
    every_minute: bool,
    step: Option<String>,
}

/// Counts the jobs queued within the window, and every minute any job spent in it.
pub fn report(jobs: &[Job], window: Window, ask: &Ask) -> Report {
    let mut groups: BTreeMap<(&str, Option<&str>), Vec<&Job>> = BTreeMap::new();
    let within = |job: &&Job| (window.from..window.to).contains(&job.queued);
    for job in jobs.iter().filter(within) {
        let name = ask.by_job.then_some(job.name.as_str());
        groups.entry((&job.repository, name)).or_default().push(job);
    }
    let length = |(from, to)| to - from;
    let rows = groups.into_iter().map(|((repository, name), jobs)| Row {
        repository: repository.to_owned(),
        job: name.map(str::to_owned),
        jobs: jobs.len(),
        queued: Spread::of(jobs.iter().map(|j| length(j.queue(window.to))).collect()),
        ran: Spread::of(
            jobs.iter()
                .filter_map(|j| j.run(window.to).map(length))
                .collect(),
        ),
        in_step: ask
            .step
            .as_deref()
            .and_then(|step| Spread::of(jobs.iter().filter_map(|j| j.in_step(step)).collect())),
    });
    Report {
        rows: rows.collect(),
        minutes: timeline(jobs, &window),
        window,
        every_minute: ask.every_minute,
        step: ask.step.clone(),
    }
}

impl Report {
    /// How many minutes had a job running.
    pub fn busy(&self) -> usize {
        self.above(0)
    }

    /// How many minutes had more than `jobs` running at once.
    pub fn above(&self, jobs: usize) -> usize {
        self.minutes.iter().filter(|m| m.running > jobs).count()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let jobs: usize = self.rows.iter().map(|row| row.jobs).sum();
        let busy = self.busy();
        let (from, to) = (date::minute(self.window.from), date::minute(self.window.to));
        write!(
            f,
            "{jobs} jobs from {from} to {to} UTC. CI was running in {busy} minutes."
        )?;
        if !self.rows.is_empty() {
            write!(f, "\n\n{}", table(&self.table()))?;
            write!(
                f,
                "\n\nEach time is the median, then what 9 in 10 jobs stayed within, then the longest."
            )?;
        }
        let most = self.minutes.iter().map(|m| m.running).max().unwrap_or(0);
        if most > 0 {
            let head = ["JOBS AT ONCE", "MINUTES", "SHARE OF BUSY"].map(str::to_owned);
            let shares = (1..most).map(|jobs| {
                let above = self.above(jobs);
                let tenths = (above * 1000 + busy / 2) / busy;
                [
                    format!("more than {jobs}"),
                    above.to_string(),
                    format!("{}.{}%", tenths / 10, tenths % 10),
                ]
            });
            let rows: Vec<[String; 3]> = core::iter::once(head).chain(shares).collect();
            write!(f, "\n\nThe most at once was {most}.")?;
            if most > 1 {
                write!(f, "\n\n{}", table(&rows))?;
            }
        }
        if self.every_minute && !self.minutes.is_empty() {
            let head = ["MINUTE", "QUEUED", "RUNNING"].map(str::to_owned);
            let minutes = self.minutes.iter().map(|m| {
                [
                    date::minute(m.at),
                    m.queued.to_string(),
                    m.running.to_string(),
                ]
            });
            let rows: Vec<[String; 3]> = core::iter::once(head).chain(minutes).collect();
            write!(f, "\n\n{}", table(&rows))?;
        }
        Ok(())
    }
}

impl Report {
    fn table(&self) -> Vec<[String; 12]> {
        let shown = |is: bool, title| if is { title } else { "" };
        let step = self.step.is_some();
        let head = [
            "REPOSITORY",
            shown(self.rows.iter().any(|row| row.job.is_some()), "JOB"),
            "JOBS",
            "QUEUED",
            "9 IN 10",
            "LONGEST",
            "RAN",
            "9 IN 10",
            "LONGEST",
            shown(step, "IN STEP"),
            shown(step, "9 IN 10"),
            shown(step, "LONGEST"),
        ];
        let rows = self.rows.iter().map(|row| {
            let times = |spread: Option<Spread>, none: &str| match spread {
                Some(s) => [s.median, s.ninety, s.longest].map(length),
                None => [none, "", ""].map(str::to_owned),
            };
            let [queued, queued_90, queued_100] = times(row.queued, "never");
            let [ran, ran_90, ran_100] = times(row.ran, "never");
            let [in_step, in_step_90, in_step_100] = times(row.in_step, shown(step, "none"));
            [
                row.repository.clone(),
                row.job.clone().unwrap_or_default(),
                row.jobs.to_string(),
                queued,
                queued_90,
                queued_100,
                ran,
                ran_90,
                ran_100,
                in_step,
                in_step_90,
                in_step_100,
            ]
        });
        core::iter::once(head.map(str::to_owned))
            .chain(rows)
            .collect()
    }
}

/// A length of time in the largest unit that keeps it readable.
fn length(seconds: u64) -> String {
    match seconds {
        0..120 => format!("{seconds} s"),
        120..7200 => format!("{} min", (seconds + 30) / 60),
        _ => format!("{} h", (seconds + 1800) / 3600),
    }
}
