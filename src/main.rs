//! The edge: read the arguments and the machine, ask the core, print, and exit with the code
//! that docs/architecture.md, "Exit codes", gives the outcome.
#![deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

mod edge;

use std::io::{ErrorKind, Write, stderr, stdout};
use std::path::Path;
use std::process::ExitCode;

use coldframe::cli::{Command, USAGE, parse, version};
use coldframe::status::{Verdict, report};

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
        Ok(Command::Status { disk }) => match status(disk) {
            Ok((text, code)) => answer(&text, code),
            Err(why) => complain(&why, CANNOT_TELL),
        },
        Err(why) => complain(&format!("{why}\n{USAGE}"), USAGE_ERROR),
    }
}

fn status(disk: bool) -> Result<(String, u8), String> {
    let home = std::env::var_os("HOME").ok_or("cannot find the home folder: HOME is not set")?;
    let folders = edge::runners::read(&Path::new(&home).join("runners"), disk)?;
    let report = report(folders, &edge::processes::programs()?);
    let code = match report.verdict() {
        Verdict::Healthy => DONE,
        Verdict::NotHealthy => NOT_HEALTHY,
        Verdict::CannotTell => CANNOT_TELL,
    };
    Ok((report.to_string(), code))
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
