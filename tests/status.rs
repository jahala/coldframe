//! `coldframe status` on copies of real runner folders (tests/fixtures/runners), with real
//! processes standing in for the runner's own. `updated` is a runner that has updated itself,
//! so its `bin` is a link; in `fresh` it is a folder. Both `.runner` files start with a
//! byte-order mark, as GitHub's runner writes them. Private values are replaced, credentials
//! and programs are left out.

mod common;

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};

/// A home folder with runners in it.
struct Home {
    scratch: common::Scratch,
}

impl Home {
    fn new() -> Home {
        let scratch = common::Scratch::new("status");
        fs::create_dir(scratch.path.join("runners")).expect("make the runners folder");
        Home { scratch }
    }

    /// Copies a fixture in as the runner `name`, with the hook its setup script writes.
    fn runner(&self, name: &str, fixture: &str) -> PathBuf {
        let runners = fs::canonicalize(self.scratch.path.join("runners")).expect("runners folder");
        let folder = runners.join(name);
        copy(&Path::new("tests/fixtures/runners").join(fixture), &folder);
        if !folder.join("bin").exists() {
            // As the runner leaves it after updating itself.
            symlink("bin.2.338.2", folder.join("bin")).expect("link bin");
        }
        let hook = folder.join("after-job.sh");
        let env = format!(
            "LANG=en_US.UTF-8\nACTIONS_RUNNER_HOOK_JOB_COMPLETED={}\nSOME_TOKEN=never-shown\n",
            hook.display()
        );
        fs::write(folder.join(".env"), env).expect("write .env");
        folder
    }

    fn status(&self) -> (Option<i32>, String, String) {
        self.run(&["status"])
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let Output {
            status,
            stdout,
            stderr,
        } = Command::new(common::COLDFRAME)
            .args(args)
            .env("HOME", &self.scratch.path)
            .output()
            .expect("coldframe runs");
        let text = |bytes| String::from_utf8(bytes).expect("status prints UTF-8");
        (status.code(), text(stdout), text(stderr))
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir(to).expect("make a folder");
    for entry in fs::read_dir(from).expect("read a fixture folder") {
        let entry = entry.expect("read a fixture entry");
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type().expect("read an entry's kind");
        if kind.is_dir() {
            copy(&source, &target);
        } else {
            fs::copy(&source, target).expect("copy a file");
        }
    }
}

/// A real process running as one of a runner's programs, stopped when dropped.
struct StandIn(Child);

impl StandIn {
    fn start(folder: &Path, program: &str) -> StandIn {
        let path = folder.join("bin").join(program);
        if !path.exists() {
            symlink("/bin/sleep", &path).expect("link the stand-in");
        }
        StandIn(Command::new(path).arg("600").spawn().expect("stand-in"))
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The words of the table row for one runner.
fn row<'a>(out: &'a str, name: &str) -> Vec<&'a str> {
    out.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .find(|words| words.first() == Some(&name))
        .unwrap_or_else(|| panic!("no row for {name} in:\n{out}"))
}

#[test]
fn it_reads_each_runner_s_repository_state_hook_version_and_disk() {
    let home = Home::new();
    let alpha = home.runner("alpha-1", "updated");
    let beta = home.runner("beta-1", "fresh");
    fs::write(alpha.join("big"), vec![1; 3_000_000]).expect("write 3 MB");
    let _up = [
        StandIn::start(&alpha, "Runner.Listener"),
        StandIn::start(&beta, "Runner.Listener"),
    ];
    let (code, out, err) = home.status();
    assert_eq!(err, "");
    assert_eq!(
        row(&out, "alpha-1"),
        [
            "alpha-1",
            "example/alpha",
            "idle",
            "after-job.sh",
            "2.338.2"
        ]
    );
    assert_eq!(
        row(&out, "beta-1"),
        ["beta-1", "example/beta", "idle", "after-job.sh", "2.339.1"]
    );
    assert!(!out.contains("DISK"), "{out}");
    let (_, sized, _) = home.run(&["status", "--disk"]);
    assert_eq!(row(&sized, "RUNNER").last(), Some(&"DISK"));
    assert_eq!(row(&sized, "alpha-1")[5..], ["3", "MB"]);
    assert!(
        out.starts_with("Healthy: all 2 runners are online, 0 of them busy.\n"),
        "{out}"
    );
    assert!(!out.contains("never-shown"), "a value from .env was shown");
    assert_eq!(code, Some(0));
}

#[test]
fn a_stopped_runner_is_unhealthy_and_says_why_it_stopped() {
    let home = Home::new();
    home.runner("alpha-1", "updated");
    let (code, out, _) = home.status();
    assert_eq!(row(&out, "alpha-1")[2], "stopped");
    assert!(
        out.starts_with("Not healthy: 1 of 1 runners not online.\n"),
        "{out}"
    );
    assert!(
        out.contains("alpha-1 stopped. The last error in its log: Failed to create a session. The runner registration has been deleted from the server"),
        "{out}"
    );
    assert!(!out.contains("An older log's error"), "{out}");
    assert_eq!(code, Some(1));
}

#[test]
fn a_running_worker_makes_its_own_runner_busy_and_no_other() {
    let home = Home::new();
    let one = home.runner("alpha-1", "updated");
    let ten = home.runner("alpha-10", "updated");
    let _up = [
        StandIn::start(&one, "Runner.Listener"),
        StandIn::start(&ten, "Runner.Listener"),
        StandIn::start(&ten, "Runner.Worker"),
    ];
    let (code, out, _) = home.status();
    assert_eq!(row(&out, "alpha-1")[2], "idle");
    assert_eq!(row(&out, "alpha-10")[2], "busy");
    assert_eq!(code, Some(0));
}

#[test]
fn a_folder_that_was_never_registered_is_unhealthy() {
    let home = Home::new();
    let folder = home.runner("alpha-1", "fresh");
    fs::remove_file(folder.join(".runner")).expect("unregister the copy");
    let (code, out, _) = home.status();
    assert!(
        out.contains("alpha-1 is not registered with GitHub"),
        "{out}"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn a_runner_folder_that_cannot_be_read_makes_it_exit_3() {
    let home = Home::new();
    let good = home.runner("beta-1", "fresh");
    let _up = StandIn::start(&good, "Runner.Listener");
    let locked = home.runner("alpha-1", "updated").join(".runner");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("lock the file");
    let (code, out, _) = home.status();
    assert!(
        out.starts_with("Cannot tell: 1 of 2 runner folders could not be read.\n"),
        "{out}"
    );
    assert!(
        out.contains("alpha-1 could not be read: .runner: Permission denied"),
        "{out}"
    );
    assert_eq!(code, Some(3));

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).expect("unlock the file");
    fs::write(&locked, "not json").expect("break the file");
    let (code, out, _) = home.status();
    assert!(
        out.contains("alpha-1 could not be read: .runner: "),
        "{out}"
    );
    assert_eq!(code, Some(3));
}

#[test]
fn a_mac_with_no_runners_folder_makes_it_exit_3_and_an_empty_one_is_healthy() {
    let home = Home::new();
    fs::create_dir(home.scratch.path.join("runners/not-a-runner")).expect("make a folder");
    let (code, out, _) = home.status();
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "Healthy: there are no runners here.\n")
    );

    let bare = common::Scratch::new("status");
    let out = Command::new(common::COLDFRAME)
        .arg("status")
        .env("HOME", &bare.path)
        .output()
        .expect("coldframe runs");
    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    let said = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        said.contains("cannot read") && said.contains("runners"),
        "{said}"
    );
}
