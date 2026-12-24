//! coldframe's core: pure functions from data to data. The edge (`src/main.rs`, and later the
//! files under `src/edge/`) reads the disk, the clock, the process table and `gh`, and passes
//! what it read in here (docs/architecture.md, "Shape").
//!
//! `no_std` is what keeps it pure: without the standard library there is no disk, clock,
//! environment, process, network or terminal to reach, so the compiler refuses I/O here.
#![no_std]
#![deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt;

/// The usage line every usage error prints. Commands join it as they land.
pub const USAGE: &str = "usage: coldframe --version | --help";

/// What one invocation asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Version,
    Help,
}

/// Why the arguments ask for nothing coldframe can do.
#[derive(Debug, PartialEq, Eq)]
pub enum UsageError {
    NoCommand,
    NotACommand(String),
    TakesNoArguments(String),
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UsageError::NoCommand => write!(f, "no command given"),
            UsageError::NotACommand(word) => write!(f, "not a command: {word}"),
            UsageError::TakesNoArguments(flag) => write!(f, "{flag} takes no arguments"),
        }
    }
}

pub fn version() -> String {
    format!("coldframe {}", env!("CARGO_PKG_VERSION"))
}

/// Reads the arguments, the program name left out.
pub fn parse(args: &[String]) -> Result<Command, UsageError> {
    let (first, rest) = args.split_first().ok_or(UsageError::NoCommand)?;
    let command = match first.as_str() {
        "--version" => Command::Version,
        "--help" => Command::Help,
        _ => return Err(UsageError::NotACommand(first.to_string())),
    };
    if rest.is_empty() {
        Ok(command)
    } else {
        Err(UsageError::TakesNoArguments(first.to_string()))
    }
}
