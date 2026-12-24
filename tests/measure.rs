//! `coldframe measure`: how long CI jobs queued and ran, worked out from GitHub's job records
//! (docs/tend/measure.tend.html). The records under tests/fixtures/measure/ are GitHub's own
//! answers, with each repository's name replaced by a letter and unused fields left out.

mod common;

use std::time::{SystemTime, UNIX_EPOCH};

use coldframe::date::{date, parse};
use coldframe::measure::{Ask, Job, Spread, Window, jobs, report, timeline};
use common::Home;

const MINUTE: u64 = 60;

fn at(time: &str) -> u64 {
    parse(time).unwrap_or_else(|| panic!("not a time: {time}"))
}

/// A job of repository A, from the times it was created, started and completed.
fn job(created: &str, started: &str, completed: &str) -> Job {
    Job {
        repository: "A".to_string(),
        name: "tests".to_string(),
        queued: at(created),
        started: Some(at(started)),
        ended: Some(at(completed)),
        steps: Vec::new(),
    }
}

fn day(date: &str, days: u64) -> Window {
    let from = at(&format!("{date}T00:00:00Z"));
    Window {
        from,
        to: from + days * 24 * 60 * MINUTE,
    }
}

#[test]
fn a_time_is_read_as_github_writes_it() {
    assert_eq!(at("1970-01-01T00:00:00Z"), 0);
    assert_eq!(at("2026-12-24T22:39:05Z"), 1_798_151_945);
    // Every 13th day up to 2134, which meets every month, leap year and century rule.
    for days in (0..60_000).step_by(13) {
        let seconds = days * 24 * 60 * MINUTE;
        assert_eq!(
            parse(&format!("{}T00:00:00Z", date(seconds))),
            Some(seconds)
        );
    }
    for wrong in [
        "",
        "2026-12-24",
        "2026-13-01T00:00:00Z",
        "2026-12-24T22:39:05+01:00",
    ] {
        assert_eq!(parse(wrong), None, "{wrong}");
    }
}

#[test]
fn a_minute_with_no_job_running_is_not_busy() {
    let jobs = [
        // Queued for five minutes, then ran for one and a half.
        job(
            "2026-12-24T10:00:00Z",
            "2026-12-24T10:05:00Z",
            "2026-12-24T10:06:30Z",
        ),
        job(
            "2026-12-24T10:20:00Z",
            "2026-12-24T10:20:00Z",
            "2026-12-24T10:21:00Z",
        ),
    ];
    let minutes = timeline(&jobs, &day("2026-12-24", 1));
    let busy: Vec<u64> = minutes
        .iter()
        .filter(|m| m.running > 0)
        .map(|m| m.at)
        .collect();
    assert_eq!(
        busy,
        [
            "2026-12-24T10:05:00Z",
            "2026-12-24T10:06:00Z",
            "2026-12-24T10:20:00Z"
        ]
        .map(at)
    );
    assert_eq!(minutes.iter().filter(|m| m.queued > 0).count(), 5);
}

#[test]
fn jobs_in_the_same_minute_count_together_only_when_they_overlap() {
    let one_after_the_other = [
        job(
            "2026-12-24T10:00:00Z",
            "2026-12-24T10:00:00Z",
            "2026-12-24T10:00:20Z",
        ),
        job(
            "2026-12-24T10:00:20Z",
            "2026-12-24T10:00:20Z",
            "2026-12-24T10:00:40Z",
        ),
    ];
    let most = |jobs: &[Job]| timeline(jobs, &day("2026-12-24", 1))[0].running;
    assert_eq!(most(&one_after_the_other), 1);
    let overlapping = [
        job(
            "2026-12-24T10:00:00Z",
            "2026-12-24T10:00:00Z",
            "2026-12-24T10:00:21Z",
        ),
        job(
            "2026-12-24T10:00:20Z",
            "2026-12-24T10:00:20Z",
            "2026-12-24T10:00:40Z",
        ),
    ];
    assert_eq!(most(&overlapping), 2);
}

#[test]
fn a_job_queued_across_midnight_counts_in_both_days() {
    let jobs = [job(
        "2026-12-23T23:58:00Z",
        "2026-12-24T00:03:00Z",
        "2026-12-24T00:04:00Z",
    )];
    let queued = |from: &str, days| {
        let minutes = timeline(&jobs, &day(from, days));
        assert!(minutes.iter().all(|m| m.queued <= 1), "counted twice");
        minutes.iter().filter(|m| m.queued == 1).count()
    };
    assert_eq!(queued("2026-12-23", 1), 2);
    assert_eq!(queued("2026-12-24", 1), 3);
    assert_eq!(queued("2026-12-23", 2), 5);
}

/// One job as GitHub answers it.
fn record(times: [&str; 3], runner: &str, conclusion: &str, label: &str) -> String {
    let [created, started, completed] = times;
    format!(
        r#"{{"total_count":1,"jobs":[{{"name":"tests","created_at":"{created}","started_at":"{started}","completed_at":{completed},"runner_name":{runner},"conclusion":{conclusion},"labels":["{label}"]}}]}}"#
    )
}

#[test]
fn only_a_job_that_waited_for_this_mac_is_counted() {
    const CREATED: &str = "2026-12-24T10:00:00Z";
    const STARTED: &str = "2026-12-24T10:05:00Z";
    const ENDED: &str = "\"2026-12-24T10:06:00Z\"";
    let read = |times, runner, conclusion, label| {
        let (total, jobs) = jobs(&record(times, runner, conclusion, label), "A").expect("a record");
        assert_eq!(total, 1);
        jobs.into_iter().map(|j| (j.started, j.ended)).next()
    };
    let (start, end) = (Some(at(STARTED)), Some(at("2026-12-24T10:06:00Z")));
    let times = [CREATED, STARTED, ENDED];
    let ran = read(times, "\"a-1\"", "\"success\"", "self-hosted");
    assert_eq!(ran, Some((start, end)));
    // On GitHub's own runners, it is no load on this Mac.
    assert_eq!(read(times, "\"GitHub 1\"", "\"success\"", "macos-15"), None);
    assert_eq!(read(times, "null", "\"skipped\"", "self-hosted"), None);
    // A re-run copies the jobs that passed before, with their first start and a new creation.
    let copied = ["2026-12-24T11:00:00Z", STARTED, ENDED];
    assert_eq!(read(copied, "\"a-1\"", "\"success\"", "self-hosted"), None);
    // Cancelled before a runner took it, it queued and never ran. GitHub still names a start.
    let cancelled = read(
        [CREATED, CREATED, ENDED],
        "null",
        "\"cancelled\"",
        "self-hosted",
    );
    assert_eq!(cancelled, Some((None, end)));
    let queued = read([CREATED, CREATED, "null"], "null", "null", "self-hosted");
    assert_eq!(queued, Some((None, None)));
    let running = read([CREATED, STARTED, "null"], "\"a-1\"", "null", "self-hosted");
    assert_eq!(running, Some((start, None)));
}

#[test]
fn the_time_a_job_spent_in_a_step_is_counted_apart() {
    let steps = r#""steps":[
        {"name":"Wait for a quiet machine","started_at":"2026-12-24T10:05:10Z","completed_at":"2026-12-24T10:15:10Z"},
        {"name":"Wait for a quiet machine again","started_at":"2026-12-24T10:16:00Z","completed_at":"2026-12-24T10:16:30Z"},
        {"name":"Tests","started_at":"2026-12-24T10:17:00Z","completed_at":"2026-12-24T10:19:00Z"},
        {"name":"Not reached","started_at":null,"completed_at":null}],"labels""#;
    let times = [
        "2026-12-24T10:00:00Z",
        "2026-12-24T10:05:00Z",
        "\"2026-12-24T10:20:00Z\"",
    ];
    let page = record(times, "\"a-1\"", "\"success\"", "self-hosted");
    let (_, jobs) = jobs(&page.replace(r#""labels""#, steps), "A").expect("a record");
    let spent = |step: Option<&str>| {
        let ask = Ask {
            step: step.map(str::to_string),
            ..Ask::default()
        };
        report(&jobs, day("2026-12-24", 1), &ask).rows[0].in_step
    };
    let all = |seconds| {
        Some(Spread {
            median: seconds,
            ninety: seconds,
            longest: seconds,
        })
    };
    assert_eq!(spent(Some("quiet machine")), all(630));
    assert_eq!(spent(Some("Tests")), all(120));
    // No job reached one, so there is no time to show, and none is made up.
    assert_eq!(spent(Some("Not reached")), None);
    assert_eq!(spent(None), None);
}

/// The CI review of 2026-10-29 listed the heavy jobs of the heaviest project's 15 latest green
/// pull requests, cut at 24 rows, and read "about 10 minutes" queued and "up to 19 minutes" of
/// waiting for a quiet machine from them. These are the same 24 records.
#[test]
fn measure_gives_the_hand_count_of_the_ci_review() {
    let page = include_str!("fixtures/measure/heavy-jobs.json");
    let (_, jobs) = jobs(page, "A").expect("GitHub's records");
    // The minutes the review printed for each job, its two skipped jobs and one copy left out.
    let printed = [
        24, 46, 0, 9, 0, 23, 0, 11, 0, 15, 10, 12, 8, 15, 9, 5, 10, 17, 13, 8, 13,
    ];
    let queued = jobs
        .iter()
        .map(|job| job.started.expect("it ran") - job.queued);
    let queued: Vec<u64> = queued.map(|s| (s + MINUTE / 2) / MINUTE).collect();
    assert_eq!(queued, printed);

    let ask = Ask {
        step: Some("quiet machine".to_string()),
        ..Ask::default()
    };
    let row = &report(&jobs, day("2026-10-22", 8), &ask).rows[0];
    let near = |seconds: u64, minutes: u64| seconds.abs_diff(minutes * MINUTE) <= MINUTE;
    let (queued, waited) = (row.queued.expect("queued"), row.in_step.expect("waited"));
    assert!(near(queued.median, 10), "{queued:?}");
    assert!(near(waited.longest, 19), "{waited:?}");
}

#[test]
fn a_spread_takes_the_nearest_rank() {
    let ten = Spread::of((1..=10).rev().collect());
    let of = |median, ninety, longest| {
        Some(Spread {
            median,
            ninety,
            longest,
        })
    };
    assert_eq!(ten, of(5, 9, 10));
    assert_eq!(Spread::of(vec![7]), of(7, 7, 7));
    assert_eq!(Spread::of(Vec::new()), None);
}

fn now() -> u64 {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    since_1970.expect("the clock is past 1970").as_secs()
}

/// A home with a runner of example/alpha and one that was never registered.
fn home() -> Home {
    let home = Home::new();
    home.runner("alpha-1", "updated");
    let spare = home.runner("spare-1", "fresh");
    std::fs::rename(spare.join(".runner"), spare.join("runner-before")).expect("unregister it");
    home
}

#[test]
fn measure_asks_github_for_every_page_and_only_for_the_two_lists() {
    let home = home();
    let hour_ago = |minutes: u64| {
        let time = now() - 60 * MINUTE + minutes * MINUTE;
        format!(
            "{}:{:02}Z",
            coldframe::date::minute(time).replace(' ', "T"),
            time % 60
        )
    };
    let ran = format!("\"{}\"", hour_ago(9));
    let page = record(
        [&hour_ago(0), &hour_ago(4), &ran],
        "\"a-1\"",
        "\"success\"",
        "self-hosted",
    );
    // 101 jobs fill one page and start another. Only the first job of each is given.
    let page = page.replace("\"total_count\":1", "\"total_count\":101");
    home.gh(&format!(
        "case \"$asked\" in\n\
         */jobs\\?*) echo '{page}' ;;\n\
         *) echo '{{\"total_count\":1,\"workflow_runs\":[{{\"id\":7}}]}}' ;;\n\
         esac"
    ));
    let started = now();
    let (code, out, err) = home.run(&["measure", "--since", "2d"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    let row = out.lines().find(|line| line.starts_with("example/alpha"));
    let cells: Vec<&str> = row
        .expect("a row")
        .split("  ")
        .filter(|c| !c.is_empty())
        .collect();
    let cells: Vec<&str> = cells.into_iter().map(str::trim).collect();
    assert_eq!(
        cells,
        [
            "example/alpha",
            "2",
            "4 min",
            "4 min",
            "4 min",
            "5 min",
            "5 min",
            "5 min"
        ]
    );
    let runs = "repos/example/alpha/actions/runs";
    let expected = |since: &str| {
        [
            format!("{runs}/7/jobs?filter=all&per_page=100&page=1"),
            format!("{runs}/7/jobs?filter=all&per_page=100&page=2"),
            format!("{runs}?created=%3E%3D{since}&per_page=100&page=1"),
        ]
    };
    // Midnight may pass while coldframe runs.
    let days = [started, now()].map(|time| date(time - 3 * 24 * 60 * MINUTE));
    let calls = home.calls();
    assert!(
        days.iter().any(|since| calls == expected(since)),
        "{calls:?}"
    );
}

#[test]
fn measure_says_so_when_github_does_not_answer_in_full() {
    let cases = [
        ("echo 'HTTP 502' >&2; exit 1", "HTTP 502"),
        ("echo 'not json'", "GitHub's list of workflow_runs"),
        ("echo '[]'", "it is not a list"),
        (
            "echo '{\"total_count\":1001,\"workflow_runs\":[]}'",
            "Ask for fewer days",
        ),
    ];
    for (answer, why) in cases {
        let home = home();
        home.gh(answer);
        let (code, out, err) = home.run(&["measure"]);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{answer}");
        assert!(err.contains(why), "{answer}: {err}");
    }
    let without_gh = home();
    let (code, out, err) = without_gh.run(&["measure"]);
    assert_eq!((code, out.as_str()), (Some(3), ""));
    assert!(err.contains("cannot run gh"), "{err}");
}
