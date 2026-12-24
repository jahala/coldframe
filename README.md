# coldframe

**The bench where a change's tests run before it goes out.** coldframe looks after the self-hosted GitHub runners on your own Mac and the load they put on it. It also looks after the test tiers each project declares, so every run holds on a busy machine and leaves nothing behind.

It is one binary. There is no server and no daemon: the runners' job hooks run it, LaunchAgents you install run it, and you run it by hand.

**[plotplot.ai/coldframe](https://plotplot.ai/coldframe/)** shows what it will look like.

**Status: under construction.** `coldframe status`, `coldframe prune` and `coldframe measure` work today. The other commands land one at a time, in the order of [the map](docs/tend/coldframe.tend.html).

```
$ coldframe --version
coldframe 0.1.0
```

## What it does today

`coldframe status` answers whether CI on this Mac is healthy. It reads the runners in `~/runners` and the programs that are running, and it never calls GitHub. It names each runner with its repository, whether it is idle, busy or stopped, its hooks and its version. `coldframe status --disk` counts each runner's disk use too, which takes seconds instead of an instant. For a stopped runner it shows the last error in the runner's log.

It exits 0 when every runner is online and the last prune is sound, 1 when not, and 3 when it could not read what it needs. `coldframe status --notify` also posts a notification when the answer is not healthy.

`coldframe prune` moves what GitHub's runners leave behind to the Trash: logs last written more than 7 days ago, older versions of the runner, and leftovers of its updates. It leaves a busy runner alone, and never takes a file a runner did not make. `coldframe prune --dry-run` lists what would move, and why.

`scripts/schedule.sh on` runs both every day at 09:00.

`coldframe measure` answers how long CI jobs wait for this Mac and how many run on it at once. It reads the last 14 days of job records from GitHub through your own `gh`, and changes nothing. Each repository gets one row: how long its jobs queued and how long they ran. Below that, it says how much of CI's running time had more than 1, 2, 3 or more jobs at once.

- `--since 30d` looks further back.
- `--jobs` gives each job its own row.
- `--minutes` lists every minute in which a job queued or ran.
- `--step <text>` adds the time spent in the steps whose name holds that text.

It makes one call to GitHub for each workflow run, so a busy fortnight takes a few minutes. It exits 3 when GitHub does not answer in full.

## What it will do

| Command | What it does |
|---|---|
| `coldframe runner adopt` | Points every runner's job hooks at coldframe, restarting each one only while it is idle. |
| `coldframe run` | Runs a test tier in its own temporary folder, then reports any file, process or container it left behind. |
| `coldframe survey` | Reads every repository's workflows and runners for known traps, and the month's paid minutes. It changes nothing. |

What coldframe never does is listed in [its guardrails](AGENTS.md#guardrails). Among them: it never restarts a busy runner, never calls GitHub from a job hook, refuses a self-hosted runner on a public repository, and spends nothing.

## Install

macOS, from source. `rust-toolchain.toml` names the Rust version, and `rustup` installs it on the first build.

```bash
git clone https://github.com/jahala/coldframe
cd coldframe
cargo install --locked --path .
```

## Name

A cold frame is the low glass box beside a garden where seedlings harden off before they go outside. coldframe is where a change's tests run, on your own machine, before the change goes out. It is one tool in the plotplot garden.

## Support

[!["Buy Me A Coffee"](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://buymeacoffee.com/jahala)

## License

MIT
