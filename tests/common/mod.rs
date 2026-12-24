//! What the tests share: a temporary folder each test makes for itself, the built command, and
//! the files this repository wrote. Each test file is its own crate and uses only some of it.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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
