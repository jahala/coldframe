//! The programs running on this Mac.

use std::process::Command;

/// The path of every running program, without its arguments, which can carry other tools' keys.
pub fn programs() -> Result<Vec<String>, String> {
    let out = Command::new("/bin/ps")
        .args(["-axww", "-o", "comm="])
        .output()
        .map_err(|e| format!("cannot run ps: {e}"))?;
    if !out.status.success() {
        return Err(format!("ps failed: {}", out.status));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect())
}
