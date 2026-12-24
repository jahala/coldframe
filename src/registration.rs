//! What `.runner` says, the file GitHub's runner writes when it is registered.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use serde_json::Value;

/// The repository a runner takes jobs from, as `owner/name`. The file starts with a byte-order mark.
pub fn repository(registration: &str) -> Result<String, String> {
    let text = registration.trim_start_matches('\u{feff}');
    let json: Value = serde_json::from_str(text).map_err(|e| format!(".runner: {e}"))?;
    let url = json["gitHubUrl"]
        .as_str()
        .ok_or(".runner: it names no gitHubUrl")?;
    Ok(url
        .strip_prefix("https://github.com/")
        .unwrap_or(url)
        .to_owned())
}
