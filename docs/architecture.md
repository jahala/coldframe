# Architecture

coldframe is one Rust binary. It runs from a runner's job hooks, from LaunchAgents the owner installs, and by hand. It is never a server, a daemon or a scheduler. `AGENTS.md` says what it is for and what it is not. This page says how its parts fit and where its data lives.

## Shape

The core decides, and the edge does the I/O.

- **The core** is every file under `src/` except the edge. Its functions take data and return data: which slot to take, what to prune, what a run left behind, which survey findings hold. It does not touch the disk, the clock, the environment, the process table, the network or the terminal. It is the library crate, and `src/lib.rs` builds it without Rust's standard library (`no_std`), so the compiler refuses any of those.
- **The edge** is the binary crate, which the library cannot call: `src/main.rs`, and the files under `src/edge/`. It reads what the core needs, passes it in, and acts on the answer: it prints, moves files to the Trash, starts and stops processes, and calls `gh`.
- **Time, the home folder and every root folder are passed in.** The core never asks for today's date or for `~`. Tests pass their own.
- **One door to GitHub.** Every `gh` call goes through one function in `src/edge/github.rs`, which can only read, and only the lists it names: a repository's workflow runs and a run's jobs. `tests/hard_limits.rs` holds that no other file calls GitHub. Job hooks never reach it.

The compiler holds this rule, and `tests/shape.rs` closes the two ways around it: the library taking the standard library back, and the binary growing modules outside the edge. A core file uses `alloc` for strings and lists, and `BTreeMap` where it would use a hash map. It takes a path as text, since `std::path::Path` can read the disk.

## Built so far

- `src/cli.rs` reads the arguments. Each command joins its usage line as it lands.
- `coldframe status`: `src/edge/runners.rs` reads each runner's folder in `~/runners`, `src/edge/processes.rs` lists the running programs, and `src/status.rs` decides. A runner is online when a `Runner.Listener` started from its folder is running, and busy when a `Runner.Worker` is.

- `coldframe prune`: `src/edge/prune.rs` lists where a runner leaves things behind, `src/prune.rs` chooses, and the same edge file moves them. `src/programs.rs` answers for both commands which programs run from a runner's folder.
- `coldframe measure`: `src/edge/github.rs` reads the job records of every repository the runners in `~/runners` belong to, and `src/measure.rs` works out how long jobs queued and ran, and how many ran at once in each minute. It keeps nothing.
- `scripts/schedule.sh` installs the one LaunchAgent, which runs prune and then `status --notify` every day at 09:00.

The other commands arrive in the order of the map, `docs/tend/coldframe.tend.html`.

## Exit codes

| Code | Meaning | From |
|---|---|---|
| 0 | done, or healthy | now |
| 1 | not healthy, or, from the run scope on, the run it watched failed or left something behind | now |
| 2 | a usage error; nothing is written | now |
| 3 | coldframe cannot tell you: it could not write its answer, or could not read what it needs | now |

A failure to read is never reported as healthy or unhealthy. A reader that stops reading early, as `head` does, is not an error. `tests/cli.rs` and `tests/status.rs` hold all four codes.

## What coldframe may write and delete

- **Write:** its own folders (below), and a project's own .coldframe folder. Nothing else in a project, ever (guardrail 1).
- **Delete:** only what a runner made inside its own folder, `~/runners/<repo>-<n>` (logs in `~/runners/<repo>-<n>/_diag` last written more than 7 days ago, except the newest, superseded `bin.<version>` and `externals.<version>` folders, and `~/runners/<repo>-<n>/_work/_update`), and what a `run` scope created. It moves them to the Trash, in one folder named for the day, and says how many of each runner's; `--dry-run` names every one. Deleting for good waits for the owner's stated exception.
- `tests/hard_limits.rs` holds that coldframe's own code calls no deletion, and that only `src/edge/prune.rs` moves files or calls the Trash.

## Data and its lifetime

Every store that grows says what it keeps and what removes the rest. The rule lands with the store, in the same pull request, with a test.

| Store | Where | Keeps | Removed by | Lands in |
|---|---|---|---|---|
| Prune record | `~/Library/Application Support/coldframe/prune.json` | the latest prune's outcome only | each prune overwrites it | now |
| Files on their way to the Trash | `~/Library/Application Support/coldframe/outgoing/` | nothing after a prune | the prune itself; a killed one's by the next | now |
| Daily log | `~/Library/Logs/coldframe/daily.log` | the latest run | each run overwrites it | now |
| Slots | `~/Library/Application Support/coldframe/slots/` | at most the slot count | `hook completed`; a dead holder's slot is reclaimed | slots, not shaped yet |
| Survey reports | `~/Library/Application Support/coldframe/survey/` | the last 12 | `survey`, as it writes the 13th | survey, not shaped yet |
| Measured times | a project's .coldframe/times.json | the latest per tier | `time` overwrites it | time, not shaped yet |
| Config | `~/.config/coldframe/config.toml` | the owner's settings | the owner | the first setting anyone needs; none yet |
| Test runs | `$TMPDIR/coldframe-tests/run-<pid>/` | one run's temporary files | the run itself; a killed run's by the next run | now |

## Dependencies

`serde_json`, without the standard library, because GitHub's runner keeps its registration and its version in JSON. Each one added names why in its pull request, and the standard library comes first.
