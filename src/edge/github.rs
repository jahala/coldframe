//! The one door to GitHub (docs/architecture.md, "One door to GitHub"). It reads, through the
//! owner's own `gh`, and only the two lists below. A job hook never comes here.

use std::collections::BTreeSet;
use std::process::Command;
use std::sync::Mutex;
use std::thread;

use coldframe::date::date;
use coldframe::measure::{self, Job};

/// How many calls wait on GitHub at once.
const CALLERS: usize = 6;

/// How many a page holds, which is the most GitHub gives.
const PAGE: u64 = 100;

/// GitHub lists no more runs than this for one question.
const LISTED: u64 = 1000;

/// Every list coldframe may read.
enum List<'a> {
    /// A repository's runs created on or after a UTC date.
    Runs(&'a str, &'a str),
    /// A run's jobs, those of its earlier attempts too.
    Jobs(&'a str, u64),
}

/// Every job of these repositories' runs created since the day `from` falls on.
pub fn jobs(repositories: &BTreeSet<String>, from: u64) -> Result<Vec<Job>, String> {
    let since = date(from);
    let mut runs = Vec::new();
    for part in each(repositories.iter().collect(), |name| run_ids(name, &since))? {
        runs.extend(part);
    }
    let jobs = each(runs, |(repository, run)| {
        pages(&List::Jobs(repository, run), |page| {
            measure::jobs(page, repository)
        })
    })?;
    Ok(jobs.into_iter().flatten().collect())
}

fn run_ids<'a>(repository: &'a str, since: &str) -> Result<Vec<(&'a str, u64)>, String> {
    let ids = pages(&List::Runs(repository, since), |page| {
        let (total, ids) = measure::runs(page)?;
        if total > LISTED {
            return Err(format!(
                "{repository} has {total} runs since {since}, and GitHub lists only {LISTED}. \
                 Ask for fewer days"
            ));
        }
        Ok((total, ids))
    })?;
    // A run that starts while the pages are read moves one of them onto the next page too.
    let ids: BTreeSet<u64> = ids.into_iter().collect();
    Ok(ids.into_iter().map(|id| (repository, id)).collect())
}

/// Reads a list to its end. `read` gives the whole list's length and what it took from a page.
fn pages<T>(
    list: &List,
    read: impl Fn(&str) -> Result<(u64, Vec<T>), String>,
) -> Result<Vec<T>, String> {
    let mut all = Vec::new();
    for page in 1.. {
        let (total, items) = read(&call(list, page)?)?;
        all.extend(items);
        if page * PAGE >= total {
            break;
        }
    }
    Ok(all)
}

fn call(list: &List, page: u64) -> Result<String, String> {
    let path = match list {
        List::Runs(repository, since) => {
            format!("repos/{repository}/actions/runs?created=%3E%3D{since}&")
        }
        List::Jobs(repository, run) => {
            format!("repos/{repository}/actions/runs/{run}/jobs?filter=all&")
        }
    };
    let out = Command::new("gh")
        .args(["api", "--method", "GET"])
        .arg(format!("{path}per_page={PAGE}&page={page}"))
        .output()
        .map_err(|e| format!("cannot run gh: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("gh could not read {path}: {}", why.trim()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("gh's answer for {path}: {e}"))
}

/// Asks for every item, a few at a time, and stops asking after the first failure.
fn each<I: Send, T: Send>(
    items: Vec<I>,
    ask: impl Fn(I) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    let waiting = Mutex::new(items.into_iter());
    let caller = || -> Result<Vec<T>, String> {
        let next = || waiting.lock().ok()?.next();
        std::iter::from_fn(next)
            .map(&ask)
            .collect::<Result<Vec<T>, String>>()
            .inspect_err(|_| {
                if let Ok(mut left) = waiting.lock() {
                    left.by_ref().for_each(drop);
                }
            })
    };
    let parts: Vec<Result<Vec<T>, String>> = thread::scope(|scope| {
        let callers: Vec<_> = (0..CALLERS).map(|_| scope.spawn(caller)).collect();
        let joined = callers.into_iter().map(|caller| caller.join());
        joined
            .map(|part| part.unwrap_or_else(|_| Err("a caller of gh crashed".to_string())))
            .collect()
    });
    let parts: Result<Vec<Vec<T>>, String> = parts.into_iter().collect();
    Ok(parts?.into_iter().flatten().collect())
}
