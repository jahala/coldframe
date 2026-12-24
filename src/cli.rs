//! What one invocation asks for, read from its arguments.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// The usage line every usage error prints. Commands join it as they land.
pub const USAGE: &str = "usage: coldframe status [--disk] | --version | --help";

/// What one invocation asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Status {
        /// Count each runner's disk use too, which takes far longer than the rest.
        disk: bool,
    },
    Version,
    Help,
}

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
        ["status"] => Ok(Command::Status { disk: false }),
        ["status", "--disk"] => Ok(Command::Status { disk: true }),
        ["--version"] => Ok(Command::Version),
        ["--help"] => Ok(Command::Help),
        [command @ ("status" | "--version" | "--help"), rest @ ..] => Err(UsageError::DoesNotTake(
            (*command).to_owned(),
            rest.join(" "),
        )),
        [word, ..] => Err(UsageError::NotACommand((*word).to_owned())),
    }
}
