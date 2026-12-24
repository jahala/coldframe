//! `coldframe prune` on copies of real runner folders. macOS keeps one Trash per person
//! whatever HOME says, so a real prune here leaves one small folder in it: only one test does
//! that, and the rest use the dry run.

mod common;

use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use coldframe::date::date;
use coldframe::prune::{self, Folder, Found, listing, plan, summary};
use coldframe::status::{LastPrune, notice, report};
use common::{Home, StandIn};

const DAY: u64 = 24 * 60 * 60;

/// Writes a file, or a folder with a file in it, last written `days` ago.
fn aged(path: PathBuf, days: u64) {
    let file = if path.extension().is_some_and(|kind| kind == "log") || path.ends_with("notes.txt")
    {
        path.clone()
    } else {
        fs::create_dir_all(&path).expect("make a folder");
        path.join("content")
    };
    fs::write(&file, "x").expect("write a file");
    let then = SystemTime::now() - Duration::from_secs(days * DAY);
    for part in [&file, &path] {
        let opened = File::open(part).expect("open it");
        opened.set_modified(then).expect("set its age");
    }
}

/// A runner with one of everything: what prune takes, and what it must leave.
fn cluttered(home: &Home, name: &str) -> PathBuf {
    let folder = home.runner(name, "updated");
    for log in [
        "Runner_20261218-104615-utc.log",
        "Runner_20261201-080000-utc.log",
    ] {
        aged(folder.join("_diag").join(log), 9);
    }
    // Taken.
    aged(folder.join("_diag/Worker_20261201-080100-utc.log"), 8);
    aged(folder.join("bin.2.337.0"), 20);
    aged(folder.join("externals.2.99.1"), 20);
    aged(folder.join("_work/_update"), 2);
    // Left: written to lately, an update on its way in, and files no runner made.
    symlink("externals.2.338.2", folder.join("externals")).expect("link externals");
    aged(folder.join("externals.2.338.2"), 20);
    aged(folder.join("_diag/Worker_20261101-080000-utc.log"), 1);
    aged(folder.join("bin.2.339.0"), 20);
    aged(folder.join("_diag/notes.txt"), 90);
    aged(folder.join("_diag/Worker_mythings-myself.log"), 90);
    aged(folder.join("bin.mine"), 90);
    aged(home.scratch.path.join("runners/notes.txt"), 90);
    folder
}

/// What prune takes from a cluttered runner. The newest runner log stays, whatever its age,
/// because status reads why a runner stopped from it.
const TAKEN: [&str; 5] = [
    "_diag/Runner_20261201-080000-utc.log",
    "_diag/Worker_20261201-080100-utc.log",
    "_work/_update",
    "bin.2.337.0",
    "externals.2.99.1",
];

/// Every path in a folder, links not followed.
fn tree(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(next) = waiting.pop() {
        for entry in fs::read_dir(next).expect("read a folder") {
            let entry = entry.expect("read an entry");
            let path = entry.path();
            found.push(path.strip_prefix(folder).unwrap().display().to_string());
            if entry.file_type().expect("read a kind").is_dir() {
                waiting.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_dry_run_lists_exactly_what_has_outlived_its_use_and_moves_nothing() {
    let home = Home::new();
    let folder = cluttered(&home, "alpha-1");
    let before = tree(&folder);
    let (code, out, err) = home.run(&["prune", "--dry-run"]);
    assert_eq!(err, "");
    let listed: Vec<&str> = out
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter_map(|line| line.split("  ").next())
        .collect();
    assert_eq!(listed, TAKEN, "{out}");
    assert_eq!(tree(&folder), before);
    assert!(
        !home.scratch.path.join("Library").exists(),
        "a dry run wrote a record"
    );
    assert_eq!(code, Some(0));
}

#[test]
fn prune_moves_only_what_its_dry_run_listed_and_skips_a_busy_runner() {
    let home = Home::new();
    let idle = cluttered(&home, "alpha-1");
    let busy = cluttered(&home, "beta-1");
    let _worker = StandIn::start(&busy, "Runner.Worker");
    let (idle_before, busy_before) = (tree(&idle), tree(&busy));
    let (code, out, err) = home.run(&["prune"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let kept: Vec<String> = idle_before
        .into_iter()
        .filter(|path| !TAKEN.iter().any(|taken| Path::new(path).starts_with(taken)))
        .collect();
    assert_eq!(tree(&idle), kept);
    assert_eq!(tree(&busy), busy_before);
    assert!(out.contains("beta-1 is busy, left alone"), "{out}");
    assert!(home.scratch.path.join("runners/notes.txt").exists());

    let own = home
        .scratch
        .path
        .join("Library/Application Support/coldframe");
    assert_eq!(
        tree(&own),
        ["outgoing", "prune.json", "prune.lock"],
        "a prune left its folder behind"
    );
}

#[test]
fn a_prune_that_fails_turns_status_red_and_a_sound_one_turns_it_healthy() {
    let home = Home::new();
    let folder = home.runner("alpha-1", "updated");
    let _up = StandIn::start(&folder, "Runner.Listener");
    assert_eq!(home.status().0, Some(0), "no prune yet is not a fault");

    let log = folder.join("_diag/Runner_20261201-080000-utc.log");
    aged(log.clone(), 9);
    let diag = folder.join("_diag");
    fs::set_permissions(&diag, fs::Permissions::from_mode(0o500)).expect("lock _diag");
    let (code, _, err) = home.run(&["prune"]);
    fs::set_permissions(&diag, fs::Permissions::from_mode(0o700)).expect("unlock _diag");
    assert!(
        err.contains("alpha-1") && err.contains("Permission denied"),
        "{err}"
    );
    assert_eq!(code, Some(1));
    assert!(log.exists());
    let (code, out, _) = home.status();
    assert!(
        out.starts_with("Not healthy: the last prune failed."),
        "{out}"
    );
    assert_eq!(code, Some(1));

    aged(log, 0);
    let (code, _, _) = home.run(&["prune"]);
    assert_eq!(code, Some(0));
    let (code, out, _) = home.status();
    assert!(out.starts_with("Healthy"), "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn a_prune_older_than_two_days_is_not_healthy_and_only_that_is_worth_a_notification() {
    let at = |days: u64| {
        Some(LastPrune {
            at: 100 * DAY - days * DAY,
            problem: None,
        })
    };
    let report = |last| Ok(report(Vec::new(), &[], last, 100 * DAY));
    assert_eq!(notice(&report(None)), None);
    assert_eq!(notice(&report(at(2))), None);
    assert_eq!(
        notice(&report(at(3))).as_deref(),
        Some("Not healthy: the last prune was 3 days ago.")
    );
    assert_eq!(
        notice(&Err("cannot run ps".to_string())).as_deref(),
        Some("Cannot tell: cannot run ps"),
        "a status that could not read must not stay quiet"
    );
}

#[test]
fn a_prune_never_says_the_trash_has_what_it_does_not() {
    let moved = [("alpha-1".to_string(), 3)];
    let in_trash = summary(&[], &moved, Some("coldframe prune 2026-12-24"));
    assert!(in_trash.ends_with("is in the Trash, in \"coldframe prune 2026-12-24\"."));
    let waiting = summary(&[], &moved, None);
    assert_eq!(
        waiting,
        "alpha-1: 3 moved\nWhat was moved waits for the next prune to take it to the Trash."
    );
}

#[test]
fn a_log_outlives_its_use_a_second_after_its_seventh_day() {
    let now = 100 * DAY;
    let listed = |written: u64| {
        let files = [
            "Runner_20261201-080000-utc.log",
            "Worker_20261201-080000-utc.log",
        ];
        let found = Found {
            files: files
                .map(|name| prune::File {
                    path: format!("_diag/{name}"),
                    written,
                })
                .into(),
            linked: Vec::new(),
        };
        let folder = Folder {
            name: "alpha-1".into(),
            path: "/alpha-1".into(),
            found: Ok(found),
        };
        listing(&plan(vec![folder], &[], now))
    };
    assert_eq!(listed(now - 7 * DAY), "Nothing to move.");
    assert!(listed(now - 7 * DAY - 1).contains("Worker_"));
}

#[test]
fn a_date_is_right_across_leap_years_and_centuries() {
    for (days, expected) in [
        (0, "1970-01-01"),
        (11_016, "2000-02-29"),
        (20_811, "2026-12-24"),
        (21_914, "2029-12-31"),
        (47_541, "2100-03-01"),
    ] {
        assert_eq!(date(days * DAY), expected);
    }
}
