//! The shape (docs/architecture.md, "Shape"): the core decides and the edge does the I/O. The
//! compiler holds it. The core is the library crate, built without the standard library, so it
//! cannot name the disk, the clock, the environment, the process table, the network or the
//! terminal. The edge is the binary crate, which the library cannot call. These tests hold the
//! two ways out: the library taking the standard library back, and the binary growing files
//! outside `src/edge/` that look like core and are not.

mod common;

use std::fs;

fn is_edge(path: &str) -> bool {
    path == "src/main.rs" || path.starts_with("src/edge/")
}

/// The lines of code in a text, comments and blank lines left out.
fn code(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
}

fn takes_std_back(text: &str) -> Vec<String> {
    code(text)
        .filter(|line| line.contains("extern crate std"))
        .map(str::to_string)
        .collect()
}

/// The modules a file declares, other than `edge`.
fn modules_outside_the_edge(main: &str) -> Vec<String> {
    code(main)
        .map(|line| line.strip_prefix("pub ").unwrap_or(line))
        .filter(|line| line.starts_with("mod ") && *line != "mod edge;")
        .map(str::to_string)
        .collect()
}

#[test]
fn the_detectors_flag_their_samples() {
    assert_eq!(
        takes_std_back("// extern crate std;\nextern crate alloc;\n  extern crate std as disk;"),
        ["extern crate std as disk;"]
    );
    assert_eq!(
        modules_outside_the_edge("//! mod x;\nmod edge;\nmod slots;\npub mod prune;"),
        ["mod slots;", "mod prune;"]
    );
    assert!(is_edge("src/main.rs") && is_edge("src/edge/disk.rs") && !is_edge("src/lib.rs"));
}

#[test]
fn the_core_is_built_without_the_standard_library() {
    let lib = fs::read_to_string("src/lib.rs").expect("src/lib.rs is missing");
    assert!(code(&lib).any(|line| line == "#![no_std]"));
    let offenders = common::offenders(
        |path| path.starts_with("src/") && path.ends_with(".rs") && !is_edge(path),
        |_, text| takes_std_back(text),
    );
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn the_binary_is_only_the_edge() {
    let main = fs::read_to_string("src/main.rs").expect("src/main.rs is missing");
    assert_eq!(modules_outside_the_edge(&main), Vec::<String>::new());
}
