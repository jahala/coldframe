//! The command's conventions (docs/architecture.md, "Exit codes"): it names its version, a
//! usage error exits 2, prints nothing on standard output and writes nothing, and no argument
//! or closed output makes it crash.

mod common;

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, Output};

fn coldframe(args: &[&OsStr], cwd: &Path) -> Output {
    Command::new(common::COLDFRAME)
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("coldframe runs")
}

#[test]
fn it_names_its_version() {
    let scratch = common::Scratch::new("cli");
    let out = coldframe(&["--version".as_ref()], &scratch.path);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "coldframe 0.1.0\n");
    assert!(out.stderr.is_empty());
}

#[test]
fn help_prints_the_usage_and_exits_0() {
    let scratch = common::Scratch::new("cli");
    let out = coldframe(&["--help".as_ref()], &scratch.path);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("usage: coldframe"));
}

#[test]
fn a_usage_error_says_what_was_wrong_exits_2_and_writes_nothing() {
    let not_utf8 = OsStr::from_bytes(b"\xff");
    let cases: [(&[&OsStr], &str); 8] = [
        (
            &["status".as_ref(), "extra".as_ref()],
            "status does not take: extra",
        ),
        (
            &["status".as_ref(), "--disk".as_ref(), "extra".as_ref()],
            "status does not take: --disk extra",
        ),
        (&[], "no command given"),
        (&["frobnicate".as_ref()], "not a command: frobnicate"),
        (
            &["--version".as_ref(), "extra".as_ref()],
            "--version does not take: extra",
        ),
        (
            &["measure".as_ref(), "--since".as_ref(), "0d".as_ref()],
            "measure does not take: --since 0d",
        ),
        (
            &["measure".as_ref(), "--step".as_ref()],
            "measure does not take: --step",
        ),
        (&[not_utf8], "not a command: \u{fffd}"),
    ];
    for (args, why) in cases {
        let scratch = common::Scratch::new("cli");
        let out = coldframe(args, &scratch.path);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!(
                "coldframe: {why}\nusage: coldframe status [--disk] [--notify] | prune [--dry-run] | measure [--since <days>d] [--jobs] [--minutes] [--step <text>] | --version | --help\n"
            )
        );
        let left: Vec<_> = fs::read_dir(&scratch.path).expect("read scratch").collect();
        assert!(left.is_empty(), "{args:?} wrote into its folder");
    }
}

#[test]
fn a_reader_that_stopped_reading_is_not_an_error() {
    let (reader, writer) = std::io::pipe().expect("make a pipe");
    drop(reader);
    let out = Command::new(common::COLDFRAME)
        .arg("--help")
        .stdout(writer)
        .output()
        .expect("coldframe runs");
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn an_answer_that_cannot_be_written_exits_3() {
    let scratch = common::Scratch::new("cli");
    // A file size limit of 0 refuses the write, as a full disk would.
    let out = Command::new("/bin/sh")
        .args([
            "-c",
            r#"trap "" XFSZ; ulimit -f 0; exec "$0" --help > answer"#,
        ])
        .arg(common::COLDFRAME)
        .current_dir(&scratch.path)
        .output()
        .expect("sh runs");
    let said = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        said.starts_with("coldframe: cannot write the answer: "),
        "{said}"
    );
    assert_eq!(out.status.code(), Some(3));
}
