//! What one invocation asks for, read from its arguments.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::measure::Ask;

/// The usage line every usage error prints. Commands join it as they land.
pub const USAGE: &str = "usage: coldframe status [--disk] [--notify] | prune [--dry-run] | measure [--since <days>d] \
     [--jobs] [--minutes] [--step <text>] | --version | --help";

/// What one invocation asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Status {
        /// Count each runner's disk use too, which takes far longer than the rest.
        disk: bool,
        /// Post a notification when the answer is not healthy.
        notify: bool,
    },
    Prune {
        /// List what would move, and move nothing.
        dry_run: bool,
    },
    Measure {
        /// How many days back to look.
        days: u16,
        ask: Ask,
    },
    Version,
    Help,
}

/// How far back `measure` looks when nobody says.
const DAYS: u16 = 14;

/// Why the arguments ask for nothing coldframe can do.
#[derive(Debug, PartialEq, Eq)]
pub enum UsageError {
    NoCommand,
    NotACommand(String),
    /// The command, and what followed it.
    DoesNotTake(String, String),
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UsageError::NoCommand => write!(f, "no command given"),
            UsageError::NotACommand(word) => write!(f, "not a command: {word}"),
            UsageError::DoesNotTake(command, rest) => write!(f, "{command} does not take: {rest}"),
        }
    }
}

pub fn version() -> String {
    format!("coldframe {}", env!("CARGO_PKG_VERSION"))
}

/// Reads the arguments, the program name left out.
pub fn parse(args: &[String]) -> Result<Command, UsageError> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] => Err(UsageError::NoCommand),
        ["status", flags @ ..] if flags.iter().all(|f| ["--disk", "--notify"].contains(f)) => {
            Ok(Command::Status {
                disk: flags.contains(&"--disk"),
                notify: flags.contains(&"--notify"),
            })
        }
        ["prune"] => Ok(Command::Prune { dry_run: false }),
        ["prune", "--dry-run"] => Ok(Command::Prune { dry_run: true }),
        ["measure", flags @ ..] => measure(flags)
            .ok_or_else(|| UsageError::DoesNotTake("measure".to_owned(), flags.join(" "))),
        ["--version"] => Ok(Command::Version),
        ["--help"] => Ok(Command::Help),
        [
            command @ ("status" | "prune" | "--version" | "--help"),
            rest @ ..,
        ] => Err(UsageError::DoesNotTake(
            (*command).to_owned(),
            rest.join(" "),
        )),
        [word, ..] => Err(UsageError::NotACommand((*word).to_owned())),
    }
}

fn measure(flags: &[&str]) -> Option<Command> {
    let (mut days, mut ask) = (DAYS, Ask::default());
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match *flag {
            "--since" => days = flags.next()?.strip_suffix('d')?.parse().ok()?,
            "--jobs" => ask.by_job = true,
            "--minutes" => ask.every_minute = true,
            "--step" => ask.step = Some((*flags.next()?).to_owned()),
            _ => return None,
        }
    }
    (days > 0).then_some(Command::Measure { days, ask })
}
