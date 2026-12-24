window.tendMap = {
  "schema": "tend-export/4",
  "map": "docs/tend",
  "pages": [
    {
      "id": "adopt",
      "kind": "loop",
      "title": "adopt: every runner under coldframe's hooks, and none restarted while busy",
      "dek": "`coldframe runner adopt` points every runner's completed hook at `coldframe hook completed`, which clears the job's checkout as the runners' `after-job.sh` does today, and restarts each runner only while it is idle, since a runner reads its `.env` only when it starts. A runner with no hook gets one. The hooks never call GitHub and never read a key.",
      "narrative": [],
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
          "claim": "`hook completed` leaves the same tree as `after-job.sh` on identical copies of a dirty checkout, and touches nothing outside the runner's work folder",
          "method": "code",
          "who": null,
          "evidence": "tests/hooks.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "the hooks run with an empty home folder and a `gh` on the path that records any call, and neither is touched",
          "method": "code",
          "who": null,
          "evidence": "tests/hooks.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "on copied runner folders, adopt points every idle one's `.env` at coldframe's hooks and restarts it once, while a copy under a live process named `Runner.Worker` is not restarted and its `.env` is unchanged",
          "method": "code",
          "who": null,
          "evidence": "tests/adopt.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c4",
          "claim": "after adopt on the owner's Mac, every runner's `.env` names coldframe's hooks, the one that had no hook included",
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
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 if a hook must be a script file rather than the binary, the hook is a two-line script that runs the binary, which needs the owner's word before it ships; the started-hook spike answers which"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "adopt"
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
      "id": "coldframe",
      "kind": "loop",
      "title": "coldframe: the bench where a change's tests run before it goes out",
      "dek": "One tool owns how tests run on a self-hoster's Mac: the self-hosted runners there and the load they put on it, and test runs that leave nothing behind. The bet is proven first on the owner's Mac, and holds if, measured by [measure](measure.tend.html) before and after, paid CI minutes stay at $0 a month, the slowest repository's heavy jobs wait less at the 90th percentile, runner disk stops growing week on week, and the projects' own \"leave nothing behind\" and \"quiet machine\" mechanisms come down to one, coldframe's. It is wrong if coldframe ends up larger than the scripts and mechanisms it replaced.",
      "narrative": [
        {
          "heading": null,
          "text": "coldframe is one Rust binary, run by the runners' job hooks, by schedules the owner installs, and by hand; never a server, a daemon or a scheduler. The first milestone is six loops: [measure](measure.tend.html) and [the started-hook spike](started-hook.tend.html) decide whether a machine-wide cap is worth building; [status](status.tend.html), [prune](prune.tend.html) and [adopt](adopt.tend.html) are the disk fix and the runners' health; [the run scope](run-scope.tend.html) is \"a run leaves nothing behind\", written once. The pain they answer is on [the opportunity page](coldframe-opportunity.tend.html).",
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
          "claim": "on the owner's Mac, after adopt and prune, status reads healthy, every runner runs coldframe's hooks, and the runners' disk dropped by prune's prediction, recorded in the notes repository",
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
        "started-hook",
        "status",
        "prune",
        "adopt",
        "run-scope"
      ],
      "for": [
        "the-self-hoster",
        "the-building-agent"
      ],
      "jobEdges": [],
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
        "2026-12-24 from the handover, so they wait here too: garden.json grows from a repository to a bed's manifest when the first command ships, and whether .coldframe/times.json is committed is the owner's call when the test plan is shaped"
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
      "title": "coldframe-opportunity: every project rebuilt the same bench, and none of it bounds the machine",
      "dek": "Each project rebuilt the same CI machinery on the owner's Mac, and none of it bounds the machine as a whole. On 2026-10-29, 29 runners on an 18-core Mac held 35 GB, 6.5 GB of it logs and old runner versions nothing removed. One project's heavy jobs queued about 10 minutes and waited up to 19 more for a quiet machine, to run 3 to 6 minutes of tests. Paid minutes stopped CI twice. \"A run leaves nothing behind\" existed in six separate designs, and most of the owner's test rules had nothing checking them.",
      "narrative": [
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
      "for": [],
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
      "title": "measure: the job timeline that every before-and-after claim stands on",
      "dek": "`coldframe measure --since 14d` draws the CI job timeline per repository and for the whole machine, minute by minute: jobs queued against jobs running. It is the instrument for every claim the project loop makes, and its first answer decides whether a machine-wide cap is worth building: if CI ran above the cap (6 jobs, a third of the cores) in under 5 percent of busy minutes, the cap changes nothing and slots are not built.",
      "narrative": [],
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
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "a minute with no job running is never counted busy, and a job queued across midnight is counted once, in both days' minutes",
          "method": "code",
          "who": null,
          "evidence": "tests/measure.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "the 14-day report, kept in the private notes repository, states the share of busy minutes above the cap, and the owner and plotplot read the slots decision from it",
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
        "the-self-hoster"
      ],
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 the handover asks for this first as a script, before the binary carries it; the binary's version then has to give the script's answer on the same recorded jobs",
        "2026-11-05 the recorded jobs name the owner's private repositories, so the fixture this repository keeps replaces each name with a letter, and the full report lives in the notes repository",
        "2026-12-24 from the handover: leave out the load the owner's agents ran by hand, a 10-run stress test with 12 busy loops on 2026-10-29"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "measure"
        ],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 1,
        "open": 2
      },
      "capture": null
    },
    {
      "id": "prune",
      "kind": "loop",
      "title": "prune: each runner's files kept within their lifetimes",
      "dek": "`coldframe prune` moves to the Trash runner logs older than 7 days, runner versions the runner no longer points to, and update leftovers, one idle runner at a time, and coldframe's own logs older than 30 days. It never touches a busy runner, never a file a runner did not make, and says what it moved and why. It records its outcome, and [status](status.tend.html) turns red when the last prune failed or is older than 2 days.",
      "narrative": [],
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
          "claim": "on a copy of a real runner folder, the dry-run lists exactly the logs dated older than 7 days, the superseded runner versions and the update leftovers, and leaves a file planted in its log folder and one planted beside the runner folder",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [
            "tests/fixtures/runners/"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "prune moves to the Trash only what its dry-run listed, and skips a copied runner under a live process named `Runner.Worker`",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "a prune broken on purpose turns status red, and a sound prune leaves it healthy",
          "method": "code",
          "who": null,
          "evidence": "tests/prune.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c4",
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
          "id": "c5",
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
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 counted by hand at $0: about 8.5 GB prunable across the 31 runners, logs older than 7 days 3.9 GB, superseded versions 2.5 GB on 5 runners, update leftovers 2.1 GB on the same 5",
        "2026-11-05 a real `bin` or `externals` folder is always the current version; only a link marks the others as superseded",
        "2026-12-24 the counts of 2026-11-05 are from before the runner folders moved to ~/runners and shrank to 25, so pre-flight counts again"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "prune"
        ],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 2,
        "open": 3
      },
      "capture": null
    },
    {
      "id": "run-scope",
      "kind": "loop",
      "title": "run-scope: a run leaves nothing behind, written once",
      "dek": "`coldframe run -- <command>` runs a command inside a scope it opens: its own temporary folder, and a record of what it started. Afterwards it reports any file outside the scope, any process still alive and any container or image left, removes what it made, and fails the run when anything leaked. It replaces the six separate designs of \"a run leaves nothing behind\".",
      "narrative": [],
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
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 plotplot's ruling: files are proved against mull's check, and graft is replaced, since it has no end-of-run check (docs/decisions.md 2)",
        "2026-11-05 neither mull nor graft reads a port range; both ask the system for a free port, so the scope proves its temporary folder, and a port range waits for a project that reads one",
        "2026-11-05 kill criterion, from the design: if the scope misses a planted leak or flags a clean run, the projects keep their own checks and the run scope is dropped"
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
      "id": "started-hook",
      "kind": "loop",
      "title": "started-hook: what a runner's started hook can and cannot do",
      "dek": "Before slots are built, a spike on one runner answers what the design guesses: whether a started hook can hold a job back, whether its wait counts toward the job's `timeout-minutes`, which variables it sees, and whether the job's labels are among them, which decides how a job's weight reaches the hook. It runs on a runner of the private notes repository, so no project's workflows change and no public repository gets a runner on the owner's Mac.",
      "narrative": [],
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
          "claim": "the spike's report, in the notes repository, records for one runner whether a started hook blocks the job, whether its wait counts toward `timeout-minutes`, the names of the variables it sees, whether the job's labels are among them, and whether a `caffeinate` it starts survives the runner's cleanup",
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
        "the-self-hoster"
      ],
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 moved from coldframe's own runner to the notes repository's when coldframe went public (docs/decisions.md 7); plotplot registers that runner when the spike is ready",
        "2026-11-05 the hook records variable names, and values only for a short list that holds no secret; the runner's `.env` is restored after, and the runner restarted only while idle"
      ],
      "releases": null,
      "release": null,
      "state": "needs-you",
      "proof": {
        "from": [
          "started-hook"
        ],
        "pass": 0,
        "claimed": 0,
        "fail": 0,
        "human": 1,
        "open": 0
      },
      "capture": null
    },
    {
      "id": "status",
      "kind": "loop",
      "title": "status: one answer to whether CI on this Mac is healthy",
      "dek": "`coldframe status` names every runner folder on the machine with its repository, whether it is online, busy or idle, the hooks it runs and its disk use, and the last prune. It exits 0 when healthy, 1 when not, and 3 when it could not read what it needs, so a failure to read is never reported as healthy. Only an unhealthy status sends a notification.",
      "narrative": [],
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
          "claim": "on copies of real runner folders, credentials left out, status reads each one's repository, hooks, version and disk, a `.runner` that starts with a byte-order mark and a `bin` that is a real folder included",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [
            "tests/fixtures/runners/"
          ],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c2",
          "claim": "a copied runner folder with no `Runner.Listener` for it reads as offline and status exits 1; with a real process standing in as its listener, it reads as online and status exits 0",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c3",
          "claim": "a runner folder status cannot read makes it exit 3, never 0 or 1",
          "method": "code",
          "who": null,
          "evidence": "tests/status.rs",
          "reads": [],
          "state": "open",
          "stamp": null,
          "principal": null
        },
        {
          "id": "c4",
          "claim": "on the owner's Mac, status names every runner folder there is, and its online, busy and idle states match the runners' own service list",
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
        "the-self-hoster"
      ],
      "jobEdges": [],
      "solvedBy": [],
      "tried": [
        "2026-11-05 read at $0 on the owner's Mac: 31 runner folders for 17 repositories, 39 GB in all. `.runner` starts with a UTF-8 byte-order mark; `bin` and `externals` are links only on the 5 runners that updated themselves; every runner also holds `.runner_migrated`; folder names are lowercased while service labels keep GitHub's case, and one folder has no number",
        "2026-12-24 read again at $0: runner folders moved on 2026-11-13 to ~/runners/<repo>-<n>. There are 25 now, for 14 repositories. bin is a link on 9 of them, and 2 hold a service script but no .runner and no credentials, so status needs an answer for a folder that is not registered"
      ],
      "releases": null,
      "release": null,
      "state": "open",
      "proof": {
        "from": [
          "status"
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
      "id": "the-building-agent",
      "kind": "persona",
      "title": "the building agent: told to run the tests, on a machine it shares with everyone",
      "dek": "An agent that has just changed a project and must say whether the change holds before it reports done. It runs on the owner's Mac beside other agents and a dozen CI jobs, it does not know the project's test tiers by heart, and it is tempted to call a timing failure flaky and run the suite again.",
      "narrative": [
        {
          "heading": null,
          "text": "It is the middle of a busy afternoon. The agent runs the whole suite because it cannot tell which tests its change touches. Two tests fail on a timeout that passed this morning, and the run leaves a server process and a temporary folder behind, which the next agent's run trips over.",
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
          "id": null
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
      "title": "the self-hoster: GitHub's runners on a Mac they look after, to stop paying for minutes",
      "dek": "A person who runs GitHub's runners on a Mac they look after, their own or the one their team keeps for CI, so their tests stop costing paid minutes. They set the runners up once and want the machine to stay healthy without watching it. The first is the garden's owner: many projects, dozens of runners, and agents running their own tests on the same Mac.",
      "narrative": [
        {
          "heading": null,
          "text": "It is the end of a month. CI has stopped twice because the paid minutes ran out. A heavy job sat in the queue for ten minutes, then waited another nineteen for a quiet machine, to run five minutes of tests. The disk is filling with logs that nothing removes.",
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
          "id": null
        },
        {
          "text": "When many repositories' jobs land at once, I want the machine's load bounded as a whole, so heavy tests stop failing for want of ports and CPU",
          "source": "the CI review of 2026-10-29",
          "id": null
        },
        {
          "text": "When a project's tests run, here or in CI, I want them to leave nothing behind and to hold on a loaded machine, so I write that rule once instead of in every project",
          "source": "the six separate designs found on 2026-10-30",
          "id": null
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
  "gaps": [
    {
      "rule": "page-unconnected",
      "page": "coldframe-opportunity",
      "line": null,
      "message": "#coldframe-opportunity is a pain that stands alone: it names no person in `## For` — name who feels it in its `## For`",
      "explained": null
    }
  ],
  "plan": {
    "period": "Who and why",
    "question": null,
    "fix": {
      "gap": {
        "rule": "job-no-id",
        "page": "the-building-agent",
        "line": 7,
        "message": "#the-building-agent's job \"When I have changed some files, I want to run only the test tiers they touch, so I can report a verdict without running everything every time\" has no id, so no feature can name it"
      },
      "recommend": "give the job an id as the story's last word, before its source (`… so I can … #<job-id> · from …`), and name it in the `## For #the-building-agent#<job-id>` of the feature that does it; or, to leave it as it is, say why: `tend tried docs/tend/the-building-agent.tend.html \"job-no-id: <why it waits>\"`",
      "why": "A feature names the job it serves by its id, so a job without one cannot be served on the record."
    },
    "open": 10,
    "fixes": 10
  }
};
