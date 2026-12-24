//! The runner folders on this Mac.

use std::collections::{BTreeSet, HashSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use coldframe::registration::repository;
use coldframe::status::{Files, Folder};

/// How much of a log's end is read. The last error sits within the last few lines.
const LOG_TAIL: u64 = 64 * 1024;

/// How many folders are read at once. Counting disk use is nearly all of the time. On the
/// owner's 25 runners, 540,000 files, 4 readers took 9.5 s, 8 took 7.7 s and 16 took 6.4 s, on
/// a Mac busy with other jobs.
const READERS: usize = 8;

/// Reads every runner folder under `root`, in the order of their names.
/// Their disk use is counted only when `disk` asks for it.
pub fn read(root: &Path, disk: bool) -> Result<Vec<Folder>, String> {
    let waiting = Mutex::new(folders(root)?.into_iter());
    let mut read: Vec<Folder> = thread::scope(|scope| {
        let readers: Vec<_> = (0..READERS)
            .map(|_| {
                scope.spawn(|| {
                    let next = || waiting.lock().ok()?.next();
                    std::iter::from_fn(next).map(|p| folder(&p, disk)).collect()
                })
            })
            .collect();
        let parts = readers.into_iter().map(|reader| reader.join());
        parts.collect::<Result<Vec<Vec<Folder>>, _>>()
    })
    .map_err(|_| "a reader of the runner folders crashed".to_string())?
    .into_iter()
    .flatten()
    .collect();
    read.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(read)
}

/// The folders under `root` that hold a runner, in the order of their names.
pub fn folders(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found =
        runner_folders(root).map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    found.sort();
    Ok(found)
}

/// The repositories the runners under `root` take jobs from. One that was never registered takes
/// none.
pub fn repositories(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    for folder in folders(root)? {
        let read = if_there(fs::read_to_string(folder.join(".runner")))
            .map_err(|e| because(".runner", &e))
            .and_then(|text| text.as_deref().map(repository).transpose())
            .map_err(|why| format!("cannot read {}: {why}", name(&folder)))?;
        found.extend(read);
    }
    Ok(found)
}

/// GitHub's runner ships a `config.sh`.
fn runner_folders(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(fs::canonicalize(root)?)? {
        let path = entry?.path();
        // A folder that cannot be looked into may hold a runner, so it is read, and says why not.
        if path.is_dir() && path.join("config.sh").try_exists().unwrap_or(true) {
            found.push(path);
        }
    }
    Ok(found)
}

fn folder(path: &Path, disk: bool) -> Folder {
    Folder {
        name: name(path),
        path: path.to_string_lossy().into_owned(),
        files: files(path, disk),
    }
}

fn files(folder: &Path, disk: bool) -> Result<Files, String> {
    const MANIFEST: &str = "bin/Runner.Listener.deps.json";
    let text =
        |name: &str| if_there(fs::read_to_string(folder.join(name))).map_err(|e| because(name, &e));
    Ok(Files {
        registration: text(".runner")?,
        env: text(".env")?.unwrap_or_default(),
        manifest: text(MANIFEST)?.ok_or_else(|| format!("{MANIFEST}: it is missing"))?,
        log: newest_log(&folder.join("_diag")).map_err(|e| because("_diag", &e))?,
        disk_bytes: disk
            .then(|| disk_use(folder))
            .transpose()
            .map_err(|e| because("its size", &e))?,
    })
}

/// What could not be read or moved, and why, without Rust's `(os error 13)`.
pub fn because(what: &str, error: &io::Error) -> String {
    let text = error.to_string();
    let why = text.split(" (os error").next().unwrap_or(&text);
    format!("{what}: {why}")
}

/// The last part of a path.
pub fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// A time in seconds since 1970.
pub fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// A file that is not there is an answer. Any other failure is not.
pub fn if_there<T>(read: io::Result<T>) -> io::Result<Option<T>> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The end of the runner's newest log. A log's name carries its start time, so the last name
/// is the newest.
fn newest_log(diag: &Path) -> io::Result<Option<String>> {
    let Some(entries) = if_there(fs::read_dir(diag))? else {
        return Ok(None);
    };
    let mut newest: Option<PathBuf> = None;
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with("Runner_") {
            newest = newest.max(Some(entry.path()));
        }
    }
    let tail = |path: PathBuf| -> io::Result<String> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        file.seek(SeekFrom::Start(length.saturating_sub(LOG_TAIL)))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    newest.map(tail).transpose()
}

/// The disk blocks a folder holds, in bytes. A file with several names counts once, and one
/// that a running job removes meanwhile counts as gone.
fn disk_use(folder: &Path) -> io::Result<u64> {
    let mut bytes = 0;
    let mut shared = HashSet::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(next) = waiting.pop() {
        let Some(entries) = if_there(fs::read_dir(next))? else {
            continue;
        };
        for entry in entries {
            let entry = entry?;
            let Some(data) = if_there(entry.metadata())? else {
                continue;
            };
            if data.is_dir() {
                waiting.push(entry.path());
            } else if data.nlink() > 1 && !shared.insert((data.dev(), data.ino())) {
                continue;
            }
            bytes += data.blocks() * 512;
        }
    }
    Ok(bytes)
}
