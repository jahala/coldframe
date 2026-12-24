//! The edge: read the arguments, ask the core, print, and exit with the code that
//! docs/architecture.md, "Exit codes", gives the outcome.
#![deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::io::{ErrorKind, Write, stderr, stdout};
use std::process::ExitCode;

use coldframe::{Command, USAGE, parse, version};

const USAGE_ERROR: u8 = 2;
const CANNOT_TELL: u8 = 3;

fn main() -> ExitCode {
    // An argument that is not UTF-8 names no command, so it is only ever shown back.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    match parse(&args) {
        Ok(Command::Version) => answer(&version()),
        Ok(Command::Help) => answer(USAGE),
        Err(why) => {
            complain(&format!("{why}\n{USAGE}"));
            ExitCode::from(USAGE_ERROR)
        }
    }
}

/// Prints the answer. A reader that stopped reading, as `head` does, has what it wanted.
fn answer(text: &str) -> ExitCode {
    match writeln!(stdout(), "{text}") {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            complain(&format!("cannot write the answer: {error}"));
            ExitCode::from(CANNOT_TELL)
        }
        _ => ExitCode::SUCCESS,
    }
}

fn complain(text: &str) {
    // With standard error closed there is nowhere left to say so. The exit code still tells.
    let _ = writeln!(stderr(), "coldframe: {text}");
}
