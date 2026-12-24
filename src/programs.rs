//! Which of the running programs were started from a runner's folder. `programs` holds the
//! path of every program running on the machine.

use alloc::string::String;

/// Whether one of a runner folder's own programs is running.
pub fn runs(folder: &str, program: &str, programs: &[String]) -> bool {
    from(folder, programs).any(|rest| rest.rsplit('/').next() == Some(program))
}

/// Whether any program was started from inside a folder.
pub fn runs_from(folder: &str, programs: &[String]) -> bool {
    from(folder, programs).next().is_some()
}

/// The programs started from a folder, by their path inside it.
fn from<'a>(folder: &'a str, programs: &'a [String]) -> impl Iterator<Item = &'a str> {
    programs
        .iter()
        .filter_map(move |path| path.strip_prefix(folder)?.strip_prefix('/'))
}
