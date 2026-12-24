//! Moves what the core chose to the Trash, and keeps the record of the last prune. This is the
//! only place where coldframe removes anything (tests/hard_limits.rs).

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use coldframe::prune::{Folder, Found, Item, Plan, Step, is_busy};
use coldframe::status::LastPrune;

use super::runners::{because, if_there, name, seconds};
use super::{processes, runners};

/// Reads where each runner under `root` leaves things behind.
pub fn read(root: &Path) -> Result<Vec<Folder>, String> {
    let folders = runners::folders(root)?.into_iter().map(|path| Folder {
        name: name(&path),
        path: path.to_string_lossy().into_owned(),
        found: found(&path).map_err(|e| because("its files", &e)),
    });
    Ok(folders.collect())
}

fn found(folder: &Path) -> io::Result<Found> {
    let mut files = Vec::new();
    for place in ["", "_diag", "_work"] {
        let Some(entries) = if_there(fs::read_dir(folder.join(place)))? else {
            continue;
        };
        for entry in entries {
            let entry = entry?;
            let Some(data) = if_there(entry.metadata())? else {
                continue;
            };
            let path = Path::new(place).join(entry.file_name());
            files.push(coldframe::prune::File {
                path: path.to_string_lossy().into_owned(),
                written: seconds(data.modified()?),
            });
        }
    }
    let links = ["bin", "externals"].map(|link| fs::read_link(folder.join(link)));
    let linked = links.iter().flatten().map(|target| name(target)).collect();
    Ok(Found { files, linked })
}

/// What a prune did: how many files and folders of each runner moved, and what went wrong.
#[derive(Default)]
pub struct Done {
    pub moved: Vec<(String, usize)>,
    pub problems: Vec<String>,
    pub in_trash: bool,
}

/// coldframe's own folder, held by one prune at a time.
pub struct Own {
    folder: PathBuf,
    _lock: File,
}

impl Own {
    pub fn open(folder: PathBuf) -> Result<Own, String> {
        let failed = |e: io::Error| because(&folder.display().to_string(), &e);
        fs::create_dir_all(&folder).map_err(failed)?;
        let lock = File::create(folder.join("prune.lock")).map_err(failed)?;
        match lock.try_lock() {
            Ok(()) => Ok(Own {
                folder,
                _lock: lock,
            }),
            Err(TryLockError::WouldBlock) => Err("another prune is running".to_string()),
            Err(TryLockError::Error(e)) => Err(failed(e)),
        }
    }

    /// Moves everything in the plans into one folder called `bin`, and that folder to the
    /// Trash. A folder that a killed prune left behind goes with it.
    pub fn carry_out(&self, plans: &[Plan], bin: &str) -> Done {
        let outgoing = self.folder.join("outgoing");
        let mut done = Done::default();
        for plan in plans {
            let Step::Move(items) = &plan.step else {
                continue;
            };
            let mut moved = 0;
            if let Err(why) = gather(plan, items, &outgoing.join(bin), &mut moved) {
                done.problems.push(format!("{}: {why}", plan.name));
            }
            if moved > 0 {
                done.moved.push((plan.name.clone(), moved));
            }
        }
        let trashed = trash_all(&outgoing);
        done.in_trash = trashed.is_ok();
        done.problems.extend(trashed.err());
        done
    }

    /// Replaces the record of the last prune.
    pub fn record(&self, last: &LastPrune) -> Result<(), String> {
        let (new, record) = (self.folder.join("prune.json.new"), record(&self.folder));
        fs::write(&new, last.to_json())
            .and_then(|()| fs::rename(&new, &record))
            .map_err(|e| because(&record.display().to_string(), &e))
    }
}

fn record(own: &Path) -> PathBuf {
    own.join("prune.json")
}

pub fn last(own: &Path) -> Result<Option<LastPrune>, String> {
    let path = record(own);
    let text = if_there(fs::read_to_string(&path)).map_err(|e| because("prune.json", &e))?;
    text.map(|text| LastPrune::from_json(&text)).transpose()
}

/// Moves one runner's items out of its folder, unless a job started since the plan was made,
/// and counts them in `moved`.
fn gather(plan: &Plan, items: &[Item], bin: &Path, moved: &mut usize) -> Result<(), String> {
    if items.is_empty() || is_busy(&plan.path, &processes::programs()?) {
        return Ok(());
    }
    for item in items {
        let from = Path::new(&plan.path).join(&item.path);
        let to = bin.join(&plan.name).join(&item.path);
        let gone = fs::create_dir_all(to.parent().unwrap_or(bin))
            .and_then(|()| if_there(fs::rename(from, &to)))
            .map_err(|e| because(&item.path, &e))?;
        *moved += usize::from(gone.is_some());
    }
    Ok(())
}

/// Moves each thing in a folder to the Trash.
fn trash_all(outgoing: &Path) -> Result<(), String> {
    let failed = |e: io::Error| because("the Trash", &e);
    let Some(entries) = if_there(fs::read_dir(outgoing)).map_err(failed)? else {
        return Ok(());
    };
    for entry in entries {
        let out = Command::new("/usr/bin/trash")
            .arg(entry.map_err(failed)?.path())
            .output()
            .map_err(failed)?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(format!("the Trash: {}", why.trim()));
        }
    }
    Ok(())
}
