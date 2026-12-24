//! What the tests share: a temporary folder each test makes for itself, the built command, and
//! the files this repository wrote. Each test file is its own crate and uses only some of it.
#![allow(dead_code)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A temporary folder this test creates under TMPDIR and removes when it is dropped.
/// `scripts/test.sh` points TMPDIR at a folder of its own and fails the run if anything is left.
pub struct Scratch {
    pub path: PathBuf,
}

impl Scratch {
    pub fn new(name: &str) -> Scratch {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("coldframe-{name}-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).expect("make the scratch folder");
        Scratch { path }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // The one removal a run may make: the temporary folder it created itself.
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// The path of the coldframe binary this test run built.
pub const COLDFRAME: &str = env!("CARGO_BIN_EXE_coldframe");

/// Every file this repository wrote: tracked, or new and not ignored.
pub fn own_files() -> Vec<String> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git ls-files failed");
    String::from_utf8(out.stdout)
        .expect("git lists paths as UTF-8")
        .split('\0')
        .filter(|path| !path.is_empty() && Path::new(path).is_file())
        .map(str::to_string)
        .collect()
}

/// What `detect` finds in the files `applies` picks, one line per file with a finding. `detect`
/// is given the file's path and text. A check that reads nothing proves nothing, so this fails
/// when no file is picked, or when one cannot be read.
pub fn offenders(
    applies: impl Fn(&str) -> bool,
    detect: impl Fn(&str, &str) -> Vec<String>,
) -> Vec<String> {
    let picked: Vec<String> = own_files().into_iter().filter(|p| applies(p)).collect();
    assert!(!picked.is_empty(), "no file to check");
    picked
        .into_iter()
        .filter_map(|path| {
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
            let found = detect(&path, &String::from_utf8_lossy(&bytes));
            (!found.is_empty()).then(|| format!("{path}: {found:?}"))
        })
        .collect()
}

/// A home folder with runners in it.
pub struct Home {
    pub scratch: Scratch,
}

impl Home {
    pub fn new() -> Home {
        let scratch = Scratch::new("status");
        fs::create_dir(scratch.path.join("runners")).expect("make the runners folder");
        Home { scratch }
    }

    /// Copies a fixture in as the runner `name`, with the hook its setup script writes.
    pub fn runner(&self, name: &str, fixture: &str) -> PathBuf {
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

    pub fn status(&self) -> (Option<i32>, String, String) {
        self.run(&["status"])
    }

    /// The first folder on coldframe's PATH, which holds only what a test puts there.
    pub fn bin(&self) -> PathBuf {
        self.scratch.path.join("tools")
    }

    /// Puts a `gh` on coldframe's PATH that notes the path it is asked for in `calls`, then runs
    /// `answer`, a shell script that finds that path in `$asked`.
    pub fn gh(&self, answer: &str) {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir(self.bin()).expect("make the tools folder");
        let calls = self.scratch.path.join("calls");
        let gh = format!(
            "#!/bin/sh\nfor asked; do :; done\necho \"$asked\" >> '{}'\n{answer}\n",
            calls.display()
        );
        let path = self.bin().join("gh");
        fs::write(&path, gh).expect("write gh");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("let gh run");
    }

    /// What was asked of `gh`, sorted, since coldframe asks several things at once.
    pub fn calls(&self) -> Vec<String> {
        let calls = fs::read_to_string(self.scratch.path.join("calls")).unwrap_or_default();
        let mut calls: Vec<String> = calls.lines().map(str::to_string).collect();
        calls.sort();
        calls
    }

    pub fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let Output {
            status,
            stdout,
            stderr,
        } = Command::new(COLDFRAME)
            .args(args)
            .env("HOME", &self.scratch.path)
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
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
pub struct StandIn(Child);

impl StandIn {
    pub fn start(folder: &Path, program: &str) -> StandIn {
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
