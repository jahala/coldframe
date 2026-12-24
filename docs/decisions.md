# Decisions

Each decision with its context, what was chosen and why. Numbered in order, never renumbered. A decision that is replaced stays, with a line naming the one that replaced it.

## 1. Build in slices, one pull request at a time

Replaced in part by decision 8: the plan's home is now the tend2 map, and its slices are the map's capabilities. One pull request at a time still holds.

2026-11-05. The design's build order has eight steps, some too big for one review. Each step is cut into slices in a build plan, and each slice is one pull request with its failing test first. One pull request is open at a time. A step waits only for the steps it depends on, so step 1 (prune and status) does not wait for step 0 (measure and spike). plotplot ruled this on 2026-11-05: the design's "step 1 does not wait on step 0" wins over the handover's "each step lands before the next".

## 2. Step 2's known cases: mull for files, and graft replaced

2026-11-05. The design named graft and mull as the known cases for the run scope. On 2026-11-05 graft had no end-of-run leftover check, and neither project checked processes or containers. plotplot ruled: prove files against mull's own check, and replace graft with whichever of the owner's three private projects with leftover checks has an end-of-run check for processes or containers. If none has one, those two kinds are proved against planted leaks with a control (a clean run passes, one run leaks each kind once), and the result is recorded as weaker evidence. plotplot fixes the design's line about graft.

## 3. The started-hook spike runs on coldframe's own runner

Replaced by decision 7: a public repository gets no runner on the owner's Mac.

2026-11-05. The design put the spike on a runner of a quiet private repository. Running it on coldframe's own runner changes no other repository or workflow. plotplot agreed, on the condition that the spike records whether the hook can see the job's labels, because that decides how slots read a job's weight.

## 4. `audit` becomes `survey`, and `runner adopt` stays

2026-11-05. pleach and tend both have an `audit`, and the garden reads the word as theirs. plotplot chose `survey`, what a gardener does to a bed, and makes the same change in the design. `runner adopt` stays, because "runner" is GitHub's own word for what it adopts.

## 5. The core does no I/O, and a test holds it

The rule stands. How it is held is replaced by decision 11.

2026-11-05. The garden's shape is pure functions in the core and I/O at the edge. Written as prose only, it drifts. `tests/shape.rs` fails when a file under `src/`, other than `src/main.rs` and the edge's files, reaches for the disk, the clock, the environment, the process table, the network or the terminal. It reads text, so it can miss a use it has no marker for. It proves its detector on a sample.

## 6. A killed test run is cleaned by the next run, through the Trash

2026-11-05. A run killed outright cannot remove its own temporary folder. The next run of `scripts/test.sh` moves the folder of any earlier run whose process is gone to the Trash. It uses `trash`, not `rm`, because the folder is not one that run made itself, and the hard limit allows `rm` only for that. `scripts/hygiene.sh` kills a run part-way to prove it, in CI as well. If `trash` fails in a runner's session, that check fails loudly, and this decision is revisited. The cost: each run of the check on the owner's Mac adds one small folder to the owner's Trash (CI's hosted runners are thrown away after each job), and Finder's 30-day setting is off, so nothing removes it. The owner's answer to the open question on the map's bench page, whether prune may delete for good, settles this as well.

## 7. coldframe is public, from a clean history, and its CI runs on GitHub

2026-11-05. The owner chose to publish coldframe before building, so its CI runs on GitHub's hosted macOS runners at no cost, and none of it on the owner's Mac. That reverses the choice of 2026-11-03 to keep it private.

- **A new repository, not a rewritten one.** The old history carried paths on the owner's machine and details of private projects. GitHub keeps every pull request's commits under refs nobody can delete, so rewriting master would not remove them, and force-pushing is a hard limit besides. The old repository is renamed jahala/coldframe-notes and stays private, with its whole history and pull requests. A new jahala/coldframe starts from the same commits, rewritten with the research copies removed and private names and paths replaced.
- **Nothing private in the public repository.** `tests/public.rs` fails on a path on the owner's machine or the name of a private project. Evidence about the owner's machine goes to the notes repository.
- **CI never runs on the owner's Mac.** `tests/workflow.rs` refuses a self-hosted runner, so guardrail 6 holds for coldframe itself.
- **What it costs.** The started-hook spike (step 0b) needs a self-hosted runner, and cannot use coldframe's own. It moves to a runner on the private notes repository. plotplot confirmed this on 2026-11-05, and registers that runner when step 0b is ready.

## 8. The plan lives on the tend2 map, and the page shows the finished tool

Replaced in part: by decision 9 for the page, and by decision 10 for the tool's name, the map's folder and CI's pin. The plan still lives on the map.

2026-11-05. The owner, through plotplot-design, asked for coldframe's work to be planned in tend2, like the garden's other tools, and for the project page to describe the finished tool under an "under construction" ribbon.

- **The map replaces the build plan.** `docs/tend2/` holds a project loop, a persona, an opportunity and one loop per piece of the first milestone: measure, the started-hook spike, status, prune, adopt and the run scope. Each loop's bar and control are in its checks' claims. Work not decided yet waits in the project loop's `## Tried`, since the map holds only decided bets. The build plan and its slice names are gone.
- **The installed tend2 lints the map.** The handover pinned tend at `c17ed38` and forbade the installed `tend2`. On 2026-11-05 the installed one was tend's newest commit, `484ffdf`, six weeks ahead of that pin, and the owner asked why the old one was being built. Local lints use the installed `tend2`, and CI pins `484ffdf` so both read the map alike.
- **The page shows the finished tool, honestly.** The hero's frame previews what `coldframe status` will print, titled "preview", beside the ribbon. `tests/page.rs` fails the day a real command ships while the ribbon or the preview is still there.

## 9. The project page lives with the garden's site

2026-11-13, the owner's word: "we dont really NEED a gh page for each bed". The page moved to https://plotplot.ai/coldframe/, in jahala/plotplot-ai, and plotplot keeps it current. On 2026-12-24 this repository dropped its copy and everything only the copy used: its test, its CI job, the brand pin and the Pages switch. No redirect stays behind.

## 10. The map moves to tend 1.0

2026-12-24. tend2 became tend 1.0, with new names for the folder and its pages. `tend upgrade` converted the map to docs/tend, and CI pins the installed tend's commit, `d716545`. The upgrade also writes its own wording into the tend section of `AGENTS.md`. That wording breaks this repository's rule on em dashes, so the section keeps the repository's own.

## 11. The compiler holds the core apart from I/O

2026-12-24. The text check of decision 5 looked for words such as `fs::`. It missed `path.exists()` and a renamed import, and both read the disk. The core is now built without Rust's standard library, so code that reaches for the disk, the clock or a process does not compile. The cost is small: a core file imports strings and lists from `alloc`, uses `BTreeMap` in place of a hash map, and takes a path as text.

Alternatives turned down: a longer list of words, which misses the next one, and clippy's list of banned functions, which has to name every function in the standard library that does I/O.

## 12. The decision log may name files that are gone

2026-12-24. `tests/references.rs` used to require every path in this log to exist, so removing a file meant rewriting an old decision. It now checks the pages that describe the tree as it is: the core page, the README, architecture and engineering. That is what the garden's fit check F7 asks for.

## 13. The handover is gone

2026-12-24, on the owner's yes. The brief coldframe was planted with repeated the map, the design and `docs/engineering.md`, and parts of it had been overruled. What only it held is now in the Tried lines of the loops it concerns. Older entries here and on the map still name it, as history.

## 14. A broken map does not block a merge

2026-12-24. The audit suggested that the branch rule on master also name the `map` job. The owner was unsure and leaned against it, so nothing changed: only `check` blocks a merge. The map job still runs, and a red one is read before merging.

## 15. Status reads this Mac and never calls GitHub

2026-12-24. Status could have asked GitHub whether each runner is online. On the owner's Mac, a running `Runner.Listener` and `Runner.Worker` gave the same answer as GitHub for all 23 registered runners. Reading locally needs no key and no network, so status also works in a job hook's session and when GitHub is down. The last error in the runner's own log says what GitHub would not: 6 of the 10 stopped runners had lost their registration.

Disk use is counted only when `--disk` asks. The owner's 25 runners hold 540,000 files, and counting them took 8 to 34 seconds on a busy Mac and added to its load. The verdict does not need it, and a health check that is slow is one nobody runs.

The last prune and the notification moved from the status loop to the prune loop. There is no prune to report yet, and a notification needs the schedule that prune brings.

## 16. CI follows the installed tend

2026-12-24. The installed tend moved from `d716545` to `4e88aee`, which asks for one-sentence summaries and plain titles, and adds overview pages to the map. The map follows, and CI pins that commit, so the tend that writes a stamp is the tend that checks it. This replaces the pin in decision 10.

## 17. Prune goes by when a file was last written, and moves one folder to the Trash

2026-12-24. Checked on the owner's 25 runners before any code:

- **A log's name holds its start, not its end.** Seven logs had old names and were still being written to. Prune reads when each was last written, and always leaves the newest runner log, because status reads from it why a runner stopped.
- **Only an older version is superseded.** While a runner updates itself, the next version sits beside the current one. Prune takes a version only when it is older than the one the link names and nothing runs from it.
- **One folder a day.** The first prune takes about 1,900 logs. They go to the Trash in one folder, "coldframe prune" and the date, laid out by runner, so they can be found and the Trash stays readable. Each file is renamed into that folder first, which is instant, so a prune that is killed leaves nothing half moved, and the next one takes the rest.

macOS has one Trash per person, whatever a test says its home is. So one test prunes for real and leaves one small folder there, as decision 6 accepts for the killed run.

## 18. The daily schedule is a script, not a command

2026-12-24. Prune and the health notification need a schedule, and coldframe is not a scheduler. `scripts/schedule.sh` installs one LaunchAgent, which runs prune and then `status --notify` at 09:00. Its log keeps the latest run only, so the 30-day lifetime for logs is not needed.

## 19. Measure comes before adopt, and in the binary from the start

2026-12-24. Measure changes nothing on the runners, and its answer decides whether slots are built, so it goes first. The handover asked for a script before the binary carried it. A throwaway script did the same count by brute force, second by second. On the same records the two agreed on every line, so nothing is left to keep in step.

Four things in GitHub's job records would have made the numbers wrong, and each has a test:

- **A copied job.** Running a run's failed jobs again copies the ones that passed into the new attempt, with a new creation time and their old start. Those are left out.
- **A job no runner took** still names a start time. It counts as queued until it was cancelled, and never as run.
- **Two jobs in one minute** are together only when they overlap, so each minute counts the most at once.
- **More than 1,000 runs** in one repository are not all listed. Measure stops and says so.

The CI review of 2026-10-29 printed the queue time of each heavy job it counted. Measure gives the same minutes for all 21 that ran (`tests/fixtures/measure/`).

## 20. What measure says about slots

2026-12-24. The design drops slots if CI ran more jobs at once than the cap, 6, in under 5 percent of its busy minutes. It did, in both periods measured:

| More than | 22 to 29 October, 1,047 runs | 10 to 24 December, 223 runs |
|---|---|---|
| 3 at once | 22.4% | 21.3% |
| 4 at once | 4.2% | 7.1% |
| 5 at once | 1.2% | 4.6% |
| 6 at once | 0.4% | 1.6% |

A cap would have to be 3 to change much, and then jobs would wait in about a fifth of the busy minutes. December was quiet, with 10 of 25 runners stopped, so October is the fairer sample, and it is the clearer one. The proposal is to drop slots for CI jobs. The owner and plotplot decide, from the report in the private notes repository. Load from test runs that agents start by hand is not in these numbers, and measure cannot see it.

## 21. No cap for CI jobs, and with it no started hook and no adopt

2026-12-24. The owner said yes to dropping all three, and plotplot agrees on the cap. Decision 20 holds the numbers.

- **The cap.** CI ran more than 6 jobs at once in 0.4 percent of October's busy minutes, so a cap would almost never act.
- **The started-hook spike** was there to learn how to build the cap.
- **`runner adopt`** would point each runner's hook at coldframe. GitHub's runner takes only a `.sh`, `.ps1` or `.js` file as a hook and gives it no arguments, so adopt could only replace the working `after-job.sh` with another script. This ends the part of decision 4 that kept it.

Their two loops left the map; git keeps them. The guardrails about slots, job hooks and busy runners stay, because a later command may need them. Whether test runs that agents start should wait for each other is a separate question, and is being measured.
