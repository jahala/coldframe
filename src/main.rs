//! The edge: read the arguments and the machine, ask the core, print, and exit with the code
//! that docs/architecture.md, "Exit codes", gives the outcome.
#![deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

mod edge;

use std::io::{ErrorKind, Write, stderr, stdout};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::SystemTime;

use coldframe::cli::{Command, USAGE, parse, version};
use coldframe::date::date;
use coldframe::measure::{self, Ask, Window};
use coldframe::prune::{self, Plan};
use coldframe::status::{LastPrune, Report, Verdict, notice, report};

use edge::runners::seconds;

const DONE: u8 = 0;
const NOT_HEALTHY: u8 = 1;
const USAGE_ERROR: u8 = 2;
const CANNOT_TELL: u8 = 3;

fn main() -> ExitCode {
    // An argument that is not UTF-8 names no command, so it is only ever shown back.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    match parse(&args) {
        Ok(Command::Version) => answer(&version(), DONE),
        Ok(Command::Help) => answer(USAGE, DONE),
        Ok(Command::Status { disk, notify }) => status(disk, notify),
        Ok(Command::Prune { dry_run }) => match prune(dry_run) {
            Ok(Pruned { text, problems }) if problems.is_empty() => answer(&text, DONE),
            Ok(Pruned { text, problems }) => {
                answer(&text, DONE);
                complain(&problems.join("\ncoldframe: "), NOT_HEALTHY)
            }
            Err(why) => complain(&why, CANNOT_TELL),
        },
        Ok(Command::Measure { days, ask }) => match measure(days, &ask) {
            Ok(report) => answer(&report.to_string(), DONE),
            Err(why) => complain(&why, CANNOT_TELL),
        },
        Err(why) => complain(&format!("{why}\n{USAGE}"), USAGE_ERROR),
    }
}

/// Where coldframe reads and writes, all under the home folder.
struct Places {
    runners: PathBuf,
    own: PathBuf,
}

fn places() -> Result<Places, String> {
    let home = std::env::var_os("HOME").ok_or("cannot find the home folder: HOME is not set")?;
    let home = PathBuf::from(home);
    Ok(Places {
        runners: home.join("runners"),
        own: home.join("Library/Application Support/coldframe"),
    })
}

fn status(disk: bool, notify: bool) -> ExitCode {
    let read = read_report(disk);
    let posted = match notice(&read) {
        Some(text) if notify => edge::notification::post(&text),
        _ => Ok(()),
    };
    let told = match read {
        Err(why) => complain(&why, CANNOT_TELL),
        Ok(report) => {
            let code = match report.verdict() {
                Verdict::Healthy => DONE,
                Verdict::NotHealthy => NOT_HEALTHY,
                Verdict::CannotTell => CANNOT_TELL,
            };
            answer(&report.to_string(), code)
        }
    };
    match posted {
        Ok(()) => told,
        Err(why) => complain(&why, CANNOT_TELL),
    }
}

fn read_report(disk: bool) -> Result<Report, String> {
    let places = places()?;
    let folders = edge::runners::read(&places.runners, disk)?;
    let last = edge::prune::last(&places.own)?;
    let now = seconds(SystemTime::now());
    Ok(report(folders, &edge::processes::programs()?, last, now))
}

fn measure(days: u16, ask: &Ask) -> Result<measure::Report, String> {
    const DAY: u64 = 24 * 60 * 60;
    let repositories = edge::runners::repositories(&places()?.runners)?;
    let to = seconds(SystemTime::now());
    let from = to.saturating_sub(u64::from(days) * DAY);
    // GitHub gives up on a job that queued for a day, so a job of an earlier day may still have
    // queued or run within the window.
    let jobs = edge::github::jobs(&repositories, from.saturating_sub(DAY))?;
    Ok(measure::report(&jobs, Window { from, to }, ask))
}

struct Pruned {
    text: String,
    problems: Vec<String>,
}

fn prune(dry_run: bool) -> Result<Pruned, String> {
    let places = places()?;
    let now = seconds(SystemTime::now());
    let plan = || -> Result<Vec<Plan>, String> {
        let folders = edge::prune::read(&places.runners)?;
        Ok(prune::plan(folders, &edge::processes::programs()?, now))
    };
    if dry_run {
        let text = prune::listing(&plan()?);
        return Ok(Pruned {
            text,
            problems: Vec::new(),
        });
    }
    let own = edge::prune::Own::open(places.own.clone())?;
    let plans = plan()?;
    let bin = format!("coldframe prune {}", date(now));
    let done = own.carry_out(&plans, &bin);
    let problems = [prune::unread(&plans), done.problems].concat();
    let problem = (!problems.is_empty()).then(|| problems.join("; "));
    own.record(&LastPrune { at: now, problem })?;
    Ok(Pruned {
        text: prune::summary(&plans, &done.moved, done.in_trash.then_some(&bin)),
        problems,
    })
}

/// Prints the answer. A reader that stopped reading, as `head` does, has what it wanted.
fn answer(text: &str, code: u8) -> ExitCode {
    match writeln!(stdout(), "{text}") {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            complain(&format!("cannot write the answer: {error}"), CANNOT_TELL)
        }
        _ => ExitCode::from(code),
    }
}

fn complain(text: &str, code: u8) -> ExitCode {
    // With standard error closed there is nowhere left to say so. The exit code still tells.
    let _ = writeln!(stderr(), "coldframe: {text}");
    ExitCode::from(code)
}
