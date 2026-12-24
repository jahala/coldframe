//! A macOS notification in the owner's session.

use std::process::Command;

pub fn post(text: &str) -> Result<(), String> {
    // The text is an argument, never part of the script, so nothing in it can run.
    let script = r#"on run argv
display notification (item 1 of argv) with title "coldframe"
end run"#;
    let out = Command::new("/usr/bin/osascript")
        .args(["-e", script, text])
        .output()
        .map_err(|e| format!("cannot post a notification: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let why = String::from_utf8_lossy(&out.stderr);
        Err(format!("cannot post a notification: {}", why.trim()))
    }
}
