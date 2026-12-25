window.tendMap = {
  "schema": "tend-export/4",
  "map": "docs/tend",
  "pages": [
    {
      "id": "coldframe",
      "kind": "loop",
      "title": "The bench where a change's tests run before it goes out",
      "dek": "One tool owns how tests run on a self-hoster's Mac: the runners there, the load they put on it, and test runs that leave nothing behind.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "The bet is proven first on the owner's Mac. It holds if, measured by [measure](measure.tend.html) before and after, paid CI minutes stay at $0 a month, the slowest repository's heavy jobs wait less at the 90th percentile, runner disk stops growing week on week, and the projects' own \"leave nothing behind\" and \"quiet machine\" mechanisms come down to one, coldframe's. It is wrong if coldframe ends up larger than the scripts and mechanisms it replaced.\n\ncoldframe is one Rust binary, run by a schedule the owner installs, and by hand; never a server, a daemon or a scheduler. The first milestone is four loops: [measure](measure.tend.html) decides whether a machine-wide cap is worth building, and for CI jobs it is not; [status](status.tend.html) and [prune](prune.tend.html) are the disk fix and the runners' health; [the run scope](run-scope.tend.html) is \"a run leaves nothing behind\", written once. The pain they answer is on [the opportunity page](coldframe-opportunity.tend.html).",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [],
      "checks": [
        {
          "id": "c1",
          "claim": "the goal above states the real bet, not a placeholder",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "the suite runs, counts at least one test, and fails when a run leaves a file behind",
          "method": "code",
          "who": null,
          "evidence": "scripts/test.sh",
          "reads": [
            "tests/",
            "src/"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "the core page holds at most 150 lines, the instruction file imports it, and every path the core page, the README, architecture and engineering pages cite or link resolves",
          "method": "code",
          "who": null,
          "evidence": "tests/references.rs",
          "reads": [
            "AGENTS.md",
            "CLAUDE.md",
            "README.md",
            "docs/architecture.md",
            "docs/engineering.md"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c4",
          "claim": "no file this repository wrote carries an em dash, a placeholder or a skipped test",
          "method": "code",
          "who": null,
          "evidence": "tests/hard_limits.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c5",
          "claim": "no file carries a path on the owner's machine or the name of one of their private projects",
          "method": "code",
          "who": null,
          "evidence": "tests/public.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c6",
          "claim": "the core is built without the standard library, so it cannot do I/O, and the binary is only the edge",
          "method": "code",
          "who": null,
          "evidence": "tests/shape.rs",
          "reads": [
            "src/"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c7",
          "claim": "a usage error exits 2, an answer that cannot be written exits 3, and no argument or closed output crashes the command",
          "method": "code",
          "who": null,
          "evidence": "tests/cli.rs",
          "reads": [
            "src/"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c8",
          "claim": "on the owner's Mac, after prune, status reads healthy, and the runners' disk dropped by prune's prediction, recorded in the notes repository",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        }
      ],
      "needs": [],
      "children": [
        "measure",
        "status",
        "prune",
        "run-scope"
      ],
      "for": [
        "the-self-hoster",
        "the-building-agent"
      ],
      "jobEdges": [
        {
          "person": "the-self-hoster",
          "job": "runners-healthy"
        },
        {
          "person": "the-self-hoster",
          "job": "load-bounded"
        },
        {
          "person": "the-self-hoster",
          "job": "nothing-behind"
        },
        {
          "person": "the-building-agent",
          "job": "name-the-leak"
        }
      ],
      "solvedBy": [],
      "tried": [
        "2026-10-30 planted by plotplot with the brief, the guardrails and the first milestone (HANDOVER.md)",
        "2026-11-05 the design's build order cut into one-pull-request slices and ruled on by plotplot (docs/decisions.md 1 to 4)",
        "2026-11-05 the foundations landed in pull request 1: the documents, a guard for each rule they state, test runs that leave nothing behind, and CI",
        "2026-11-05 published from a clean history on the owner's word, with CI on GitHub's hosted macOS runners and the evidence about the owner's machine in the private notes repository (docs/decisions.md 7)",
        "2026-11-05 the build plan became this map, on the owner's direction through plotplot-design; its first milestone is the six children, and the rest waits here until it is shaped (docs/decisions.md 8)",
        "2026-11-05 scope-out: teams. A team's CI Mac fits the self-hoster, except in two jobs coldframe does not serve yet: an alert that reaches a team, where coldframe posts a macOS notification nobody sees on a headless Mac, and runners registered to an organization, where coldframe reads only runners registered to one repository. The design leaves organizations for later, if ever (jahala/plotplot:docs/ideas/coldframe.md)",
        "2026-11-05 not shaped yet, in the design's order (jahala/plotplot:docs/ideas/coldframe.md): weighted slots, only if measure's kill criterion passes; `run --load` and the run scope's check for every project's suite; the test plan (declare, time, check plan, affected); the survey (cost, workflow traps, runner safety); `runner add` and `runner remove`; the skill and the pre-push guard. Each becomes a loop when it is decided, with its bar and control fixed at pre-flight",
        "2026-12-24 the project page left for jahala/plotplot-ai on the owner's word, so its check here went with it, and two checks took its place that hold the core's shape and the exit codes (docs/decisions.md 9 and 11)",
        "2026-12-24 from the handover, so they wait here too: garden.json grows from a repository to a bed's manifest when the first command ships, and whether .coldframe/times.json is committed is the owner's call when the test plan is shaped",
        "2026-12-24 scope-out on the owner's yes: the cap for CI jobs, the started-hook spike and adopt; adopt and started-hook left the map (docs/decisions.md 21), and one runner still has no hook that empties its checkout",
        "2026-12-24 a slot for test runs that agents start waits for a measurement of the Mac's load, with its drop line written before the first sample: under 5 percent of minutes above twice the cores",
        "2026-12-25 the load measured over 119 minutes: above twice the cores in all of them, so the drop line did not drop the slot, but a simulated slot for 2 agent runs at a time still left 93 percent or more of the samples above it, because the load is many agents each starting many short programs; the proposal is not to build it, and plotplot has the numbers"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "coldframe"
        ],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 2,
        "open": 6
      },
      "capture": null
    },
    {
      "id": "coldframe-opportunity",
      "kind": "opportunity",
      "title": "Every project rebuilt the same bench, and none bounds the machine",
      "dek": "Someone who runs many projects' tests on their own Mac keeps rebuilding the same CI machinery, while disk, waiting time and paid minutes still run away.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "Each project rebuilt the same CI machinery on the owner's Mac, and none of it bounds the machine as a whole. On 2026-10-29, 29 runners on an 18-core Mac held 35 GB, 6.5 GB of it logs and old runner versions nothing removed. One project's heavy jobs queued about 10 minutes and waited up to 19 more for a quiet machine, to run 3 to 6 minutes of tests. Paid minutes stopped CI twice. \"A run leaves nothing behind\" existed in six separate designs, and most of the owner's test rules had nothing checking them.",
          "blocks": []
        },
        {
          "heading": "Why it persists",
          "text": "Each project fixes what hurts it, inside its own repository, so the fixes multiply and none of them sees the whole machine. GitHub's runner never removes its own logs or old versions. CI jobs and agents' local test runs share one Mac with nothing bounding their total load, and no tool owns \"a run leaves nothing behind\" for more than one project.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [
        "metric: paid CI minutes per month, target $0",
        "metric: the 90th-percentile wait of the slowest repository's heavy jobs, queued and waiting for a quiet machine",
        "metric: runner disk growth per week, logs and superseded runner versions included",
        "metric: the count of per-project \"leave nothing behind\" and \"quiet machine\" mechanisms, target one",
        "risk: paid minutes run out mid-month and CI stops, as it did in September and October 2026"
      ],
      "checks": [],
      "needs": [],
      "children": [],
      "for": [
        "the-self-hoster"
      ],
      "jobEdges": [],
      "solvedBy": [
        "coldframe"
      ],
      "tried": [],
      "releases": null,
      "release": null,
      "state": "desc",
      "proof": {
        "from": [],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 0,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "measure",
      "kind": "loop",
      "title": "The job timeline that every before-and-after claim stands on",
      "dek": "`coldframe measure --since 14d` shows the self-hoster, minute by minute, how many CI jobs were queued and how many ran, per repository and for the whole machine.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "It is the instrument for every claim the project loop makes. Its first answer decides whether a machine-wide cap is worth building: if CI ran above the cap (6 jobs, a third of the cores) in under 5 percent of busy minutes, the cap changes nothing and slots are not built.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [],
      "checks": [
        {
          "id": "c1",
          "claim": "on the jobs recorded over the CI review's window, measure reproduces the review's hand count for the heaviest project's heavy jobs, about 10 minutes queued and up to 19 minutes waiting for a quiet machine, each within one minute",
          "method": "code",
          "who": null,
          "evidence": "tests/measure.rs",
          "reads": [
            "tests/fixtures/measure/"
          ],
          "state": "pass",
          "stamp": "05e236c67a6960",
          "principal": "cli"
        },
        {
          "id": "c2",
          "claim": "a minute with no job running is never counted busy, and a job queued across midnight is counted once, in both days' minutes",
          "method": "code",
          "who": null,
          "evidence": "tests/measure.rs",
          "reads": [],
          "state": "pass",
          "stamp": "9b146dfff31efd",
          "principal": "cli"
        },
        {
          "id": "c3",
          "claim": "the 14-day report, kept in the private notes repository, states the share of busy minutes above the cap, and the owner and plotplot read the slots decision from it",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "pass",
          "stamp": "3b6018a1ede316",
          "principal": "chat"
        }
      ],
      "needs": [],
      "children": [],
      "for": [
        "the-self-hoster"
      ],
      "jobEdges": [
        {
          "person": "the-self-hoster",
          "job": "load-bounded"
        }
      ],
      "solvedBy": [],
      "tried": [
        "2026-11-05 the handover asks for this first as a script, before the binary carries it; the binary's version then has to give the script's answer on the same recorded jobs",
        "2026-11-05 the recorded jobs name the owner's private repositories, so the fixture this repository keeps replaces each name with a letter, and the full report lives in the notes repository",
        "2026-12-24 from the handover: leave out the load the owner's agents ran by hand, a 10-run stress test with 12 busy loops on 2026-10-29",
        "2026-12-24 built before adopt, since it changes nothing on the runners and its answer decides whether slots are built; a throwaway brute-force count stood in for the script and agreed on the same records (decision 19)",
        "2026-12-24 the review's list was the 15 latest green pull-request runs, latest attempt only, cut at 24 rows; choosing the runs any other way gave a median of 8.3 minutes instead of 9.9, so the fixture is those 24 records",
        "2026-12-24 the slots answer: more than 6 at once in 0.4 percent of busy minutes from 22 to 29 October and 1.6 percent from 10 to 24 December, under the 5 percent line in both (decision 20)",
        "2026-12-24 a repository that no longer has a runner on this Mac is not read, so its past jobs are missing from the timeline",
        "2026-12-24 human: approved c3 in chat: \"yes\""
      ],
      "releases": null,
      "release": null,
      "state": "done",
      "proof": {
        "from": [
          "measure"
        ],
        "pass": 3,
        "claimed": 0,
        "fail": 0,
        "human": 0,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "prune",
      "kind": "loop",
      "title": "Each runner's files kept within their lifetimes",
      "dek": "`coldframe prune` moves old runner logs, superseded runner versions and update leftovers to the Trash for the self-hoster, one idle runner at a time.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "It moves runner logs older than 7 days, runner versions the runner no longer points to, and update leftovers. It never touches a busy runner, never a file a runner did not make, and says what it moved and why. It records its outcome, and [status](status.tend.html) turns red when the last prune failed or is older than 2 days. It is the first command that runs on a schedule, so the schedule also runs status, and a notification goes out only when status is unhealthy.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [],
      "checks": [
        {
          "id": "c1",
          "claim": "on a copy of a real runner folder, the dry-run lists exactly the logs last written more than 7 days ago, the newest runner log left out, the superseded runner versions and the update leftovers, and leaves a file planted in its log folder and one planted beside the runner folder",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [
            "tests/fixtures/runners/",
            "src/prune.rs"
          ],
          "state": "pass",
          "stamp": "e9e33e56060483",
          "principal": "cli"
        },
        {
          "id": "c2",
          "claim": "prune moves to the Trash only what its dry-run listed, and skips a copied runner under a live process named `Runner.Worker`",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [],
          "state": "pass",
          "stamp": "5781938d1a613d",
          "principal": "cli"
        },
        {
          "id": "c3",
          "claim": "a prune broken on purpose turns status red, and a sound prune leaves it healthy",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [],
          "state": "pass",
          "stamp": "78bb6f5d1a613d",
          "principal": "cli"
        },
        {
          "id": "c4",
          "claim": "an unhealthy status, a prune older than 2 days included, is worth a notification, and a healthy one is not",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [],
          "state": "pass",
          "stamp": "980cc03d1a613d",
          "principal": "cli"
        },
        {
          "id": "c5",
          "claim": "run on every runner on the owner's Mac, each folder's measured size dropped by its dry-run prediction within 1 percent, while a copied folder prune did not run on kept its size; the record is in the notes repository",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c6",
          "claim": "the owner states whether prune may delete runner-made files for good, or keeps moving them to the Trash, where they free no space until the Trash is emptied",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        }
      ],
      "needs": [
        "status"
      ],
      "children": [],
      "for": [
        "the-self-hoster"
      ],
      "jobEdges": [
        {
          "person": "the-self-hoster",
          "job": "runners-healthy"
        }
      ],
      "solvedBy": [],
      "tried": [
        "2026-11-05 counted by hand at $0: about 8.5 GB prunable across the 31 runners, logs older than 7 days 3.9 GB, superseded versions 2.5 GB on 5 runners, update leftovers 2.1 GB on the same 5",
        "2026-11-05 a real `bin` or `externals` folder is always the current version; only a link marks the others as superseded",
        "2026-12-24 the counts of 2026-11-05 are from before the runner folders moved to ~/runners and shrank to 25, so pre-flight counts again",
        "2026-12-24 pre-flight at $0 on the 25 runners: 754 MB to take, 1,891 logs by name, and no superseded version or update leftover, since 12 GB of those were moved by hand on 2026-11-13. 7 of the logs with old names were still being written to, so age is when a log was last written (docs/decisions.md 17)",
        "2026-12-24 the owner said yes and the schedule went live: the first run moved 1,778 of the 1,779 files its dry run listed, and left the last because its runner had taken a job; it ran for about 4 minutes at a load average above 300, because macOS runs it behind all other work, and the dry run and status alone took 0.2 s and 1.7 s with 2 MB and 8 MB of memory; nothing runs between runs"
      ],
      "releases": null,
      "release": null,
      "state": "needs-you",
      "proof": {
        "from": [
          "prune"
        ],
        "pass": 4,
        "claimed": 0,
        "fail": 0,
        "human": 2,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "run-scope",
      "kind": "loop",
      "title": "A run leaves nothing behind, written once",
      "dek": "`coldframe run -- <command>` runs an agent's or a CI job's command in its own scope, then names anything it left behind and fails the run.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "The scope is its own temporary folder, and a record of what the command started. Afterwards it reports any file outside the scope, any process still alive and any container or image left, and removes what it made. It replaces the six separate designs of \"a run leaves nothing behind\".",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [],
      "checks": [
        {
          "id": "c1",
          "claim": "a stray file, a live child process and a leftover container, each planted once in a copy of mull, are each reported and fail the run, while a clean run passes",
          "method": "code",
          "who": null,
          "evidence": "tests/run_scope.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "on files, coldframe's verdict matches mull's own leftover check, run for run, on the same planted and clean runs",
          "method": "code",
          "who": null,
          "evidence": "tests/run_scope.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "the scope removes the temporary folder it made, and stops the processes it started by the ids it recorded, never by name",
          "method": "code",
          "who": null,
          "evidence": "tests/run_scope.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c4",
          "claim": "for processes and containers, the known case is the owner's private project whose own end-of-run check sees them, or, if none does, the planted leaks alone, recorded as weaker evidence",
          "method": "human",
          "who": null,
          "evidence": null,
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        }
      ],
      "needs": [],
      "children": [],
      "for": [
        "the-building-agent",
        "the-self-hoster"
      ],
      "jobEdges": [
        {
          "person": "the-building-agent",
          "job": "name-the-leak"
        },
        {
          "person": "the-self-hoster",
          "job": "nothing-behind"
        }
      ],
      "solvedBy": [],
      "tried": [
        "2026-11-05 plotplot's ruling: files are proved against mull's check, and graft is replaced, since it has no end-of-run check (docs/decisions.md 2)",
        "2026-11-05 neither mull nor graft reads a port range; both ask the system for a free port, so the scope proves its temporary folder, and a port range waits for a project that reads one",
        "2026-11-05 kill criterion, from the design: if the scope misses a planted leak or flags a clean run, the projects keep their own checks and the run scope is dropped",
        "2026-12-24 preflight on the owner's Mac: 8 containers from other work were running, so comparing the containers before and after a run would blame a clean run for another's; before any build, find a way to tell whose a container is, or leave containers out and say so",
        "2026-12-24 mull's check compares git status, ignored files included, before and after, requires its temporary folder empty, and passes over Finder's .DS_Store; coldframe has to match all three"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "run-scope"
        ],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 1,
        "open": 3
      },
      "capture": null
    },
    {
      "id": "status",
      "kind": "loop",
      "title": "One answer to whether CI on this Mac is healthy",
      "dek": "`coldframe status` tells the self-hoster which runners are online, busy or stopped, why a stopped one stopped, and by its exit code whether all is well.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "It names every runner folder on the machine with its repository, its state, the hook it runs and its version, and with `--disk` its disk use. It exits 0 when every runner is online, 1 when one is not, and 3 when it could not read what it needs, so a failure to read is never reported as healthy. It reads only this Mac: the runner folders and the process list. It never calls GitHub.\n\nOn 2026-12-24, 10 of the owner's 25 runners had been stopped for up to six days, and nothing had said so.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [],
      "signals": [],
      "checks": [
        {
          "id": "c1",
          "claim": "on copies of real runner folders, credentials left out, status reads each one's repository, hooks and version, and with `--disk` its disk use, a `.runner` that starts with a byte-order mark and a `bin` that is a real folder included",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [
            "tests/fixtures/runners/"
          ],
          "state": "pass",
          "stamp": "49bcd81819df8b",
          "principal": "cli"
        },
        {
          "id": "c2",
          "claim": "a copied runner folder with no `Runner.Listener` for it reads as offline and status exits 1; with a real process standing in as its listener, it reads as online and status exits 0",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "pass",
          "stamp": "d4c429bfba9ce5",
          "principal": "cli"
        },
        {
          "id": "c3",
          "claim": "a runner whose worker is alive reads as busy, one folder's process never counts for another whose name starts the same, and a folder with no `.runner` reads as not registered and status exits 1",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "pass",
          "stamp": "27006c8fba9ce5",
          "principal": "cli"
        },
        {
          "id": "c4",
          "claim": "for a stopped runner, status shows the last error in the runner's newest log",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "pass",
          "stamp": "99a48ebfba9ce5",
          "principal": "cli"
        },
        {
          "id": "c5",
          "claim": "a runner folder status cannot read makes it exit 3, never 0 or 1",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "pass",
          "stamp": "b825d3afba9ce5",
          "principal": "cli"
        },
        {
          "id": "c6",
          "claim": "on a Mac with runners, status names every runner folder there is, and a runner is online exactly when the service list has a process for it",
          "method": "code",
          "who": null,
          "evidence": "scripts/status-matches-services.sh",
          "reads": [],
          "state": "pass",
          "stamp": "f51eb44f1c5811",
          "principal": "cli"
        }
      ],
      "needs": [],
      "children": [],
      "for": [
        "the-self-hoster"
      ],
      "jobEdges": [
        {
          "person": "the-self-hoster",
          "job": "runners-healthy"
        }
      ],
      "solvedBy": [],
      "tried": [
        "2026-11-05 read at $0 on the owner's Mac: 31 runner folders for 17 repositories, 39 GB in all. `.runner` starts with a UTF-8 byte-order mark; `bin` and `externals` are links only on the 5 runners that updated themselves; every runner also holds `.runner_migrated`; folder names are lowercased while service labels keep GitHub's case, and one folder has no number",
        "2026-12-24 read again at $0: runner folders moved on 2026-11-13 to ~/runners/<repo>-<n>. There are 25 now, for 14 repositories. bin is a link on 9 of them, and 2 hold a service script but no .runner and no credentials, so status needs an answer for a folder that is not registered",
        "2026-12-24 read at $0 on the owner's Mac: 10 of 25 runners stopped. GitHub had deleted the registration of 6, 2 ended on a network error, and 2 folders were never registered. Each stopped service is still loaded and its last exit code is 0, so the service list alone says nothing is wrong; the newest runner log says why",
        "2026-12-24 a listener process read as online, and a worker process as busy, agreed with GitHub's own answer for all 23 registered runners, so status never calls GitHub; the one door to GitHub waits for the survey",
        "2026-12-24 the last prune and the notification moved to prune: there is no prune to report until it exists, and a notification needs the schedule prune brings",
        "2026-12-24 runner names no longer match their folder names, so status names a runner by its folder and its repository",
        "2026-12-24 counting disk use is nearly all of status's time: 540,000 files, about 8 s with 8 readers on a Mac at a load of 134. The verdict does not need it"
      ],
      "releases": null,
      "release": null,
      "state": "done",
      "proof": {
        "from": [
          "status"
        ],
        "pass": 6,
        "claimed": 0,
        "fail": 0,
        "human": 0,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "the-building-agent",
      "kind": "persona",
      "title": "An agent told to test its change, on a shared machine",
      "dek": "An agent that has just changed a project and must say whether the change holds before it reports done.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "It runs on the owner's Mac beside other agents and a dozen CI jobs, it does not know the project's test tiers by heart, and it is tempted to call a timing failure flaky and run the suite again.\n\nIt is the middle of a busy afternoon. The agent runs the whole suite because it cannot tell which tests its change touches. Two tests fail on a timeout that passed this morning, and the run leaves a server process and a temporary folder behind, which the next agent's run trips over.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [
        {
          "text": "When I have changed some files, I want to run only the test tiers they touch, so I can report a verdict without running everything every time",
          "source": "the owner's test rule \"run only the tests a change touches; when unsure, run everything\"",
          "id": null
        },
        {
          "text": "When a run fails because it left a file, a process or a container behind, I want the report to name the leak, so I can fix it rather than retry",
          "source": "the six per-project leftover checks found on 2026-10-30",
          "id": "name-the-leak"
        },
        {
          "text": "When the machine is loaded, I want my run to wait its turn rather than fail on timing, so a red result means my change broke something",
          "source": "the CI review of 2026-10-29",
          "id": null
        }
      ],
      "signals": [],
      "checks": [],
      "needs": [],
      "children": [],
      "for": [],
      "jobEdges": [],
      "solvedBy": [],
      "tried": [],
      "releases": null,
      "release": null,
      "state": "desc",
      "proof": {
        "from": [],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 0,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "the-self-hoster",
      "kind": "persona",
      "title": "The self-hoster, with GitHub's runners on their own Mac",
      "dek": "A person who runs GitHub's runners on a Mac they look after, their own or their team's, so their tests stop costing paid minutes.",
      "narrative": [
        {
          "heading": "Why it exists",
          "text": "They set the runners up once and want the machine to stay healthy without watching it. The first is the garden's owner: many projects, dozens of runners, and agents running their own tests on the same Mac.\n\nIt is the end of a month. CI has stopped twice because the paid minutes ran out. A heavy job sat in the queue for ten minutes, then waited another nineteen for a quiet machine, to run five minutes of tests. The disk is filling with logs that nothing removes.",
          "blocks": []
        }
      ],
      "shape": null,
      "flow": null,
      "capability": null,
      "view": null,
      "devices": [],
      "jobs": [
        {
          "text": "When my runners have run for months, I want them kept healthy and small without my attention, so the disk stops filling and a broken runner tells me before a job waits on it",
          "source": "the CI review of 2026-10-29",
          "id": "runners-healthy"
        },
        {
          "text": "When many repositories' jobs land at once, I want the machine's load bounded as a whole, so heavy tests stop failing for want of ports and CPU",
          "source": "the CI review of 2026-10-29",
          "id": "load-bounded"
        },
        {
          "text": "When a project's tests run, here or in CI, I want them to leave nothing behind and to hold on a loaded machine, so I write that rule once instead of in every project",
          "source": "the six separate designs found on 2026-10-30",
          "id": "nothing-behind"
        },
        {
          "text": "When I decide where a project's tests run, I want to know what CI costs and which workflows waste it, so paid minutes stay at zero",
          "source": "the paid-minute stops of September and October 2026",
          "id": null
        },
        {
          "text": "When I add a runner, I want to be stopped from putting it on a public repository, so a stranger's pull request never runs code on my Mac",
          "source": "the ci-runner skill's rule on who can open a pull request",
          "id": null
        }
      ],
      "signals": [],
      "checks": [],
      "needs": [],
      "children": [],
      "for": [],
      "jobEdges": [],
      "solvedBy": [],
      "tried": [],
      "releases": null,
      "release": null,
      "state": "desc",
      "proof": {
        "from": [],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 0,
        "open": 0
      },
      "capture": null
    }
  ],
  "gaps": [],
  "plan": {
    "period": "Who and why",
    "question": null,
    "fix": {
      "gap": {
        "rule": "job-no-id",
        "page": "the-building-agent",
        "line": 10,
        "message": "#the-building-agent's job \"When I have changed some files, I want to run only the test tiers they touch, so I can report a verdict without running everything every time\" has no id, so no feature can name it"
      },
      "recommend": "give the job an id as the story's last word, before its source (`… so I can … #<job-id> · from …`), and name it in the `## For #the-building-agent#<job-id>` of the feature that does it; or, to leave it as it is, say why: `tend tried docs/tend/the-building-agent.tend.html \"job-no-id: <why it waits>\"`",
      "why": "A feature names the job it serves by its id, so a job without one cannot be served on the record."
    },
    "open": 5,
    "fixes": 5
  }
};
