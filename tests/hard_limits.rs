//! Hard limits a file can break (AGENTS.md, "Hard limits"). Each detector is a function, and
//! each one is shown a sample it must flag, so a check that reads text proves it still finds
//! what it looks for.

mod common;

use std::fs;

/// Placeholder and skip markers, built from pieces so this file does not carry them itself.
fn placeholder_markers() -> [String; 5] {
    [
        ["TO", "DO"].concat(),
        ["FIX", "ME"].concat(),
        ["todo", "!("].concat(),
        ["unimplemented", "!("].concat(),
        ["#[", "ignore"].concat(),
    ]
}

/// tend's renderer and its views, written beside the map by tend. Their prose is tend's.
const VENDORED: [&str; 7] = [
    "docs/tend/loop.css",
    "docs/tend/loop.js",
    "docs/tend/map.js",
    "docs/tend/components.html",
    "docs/tend/first.html",
    "docs/tend/index.html",
    "docs/tend/overview.html",
];

fn em_dashes(text: &str) -> bool {
    text.contains('\u{2014}')
}

/// Deletion calls. coldframe's own code deletes nothing: `src/edge/prune.rs` moves files to
/// the Trash, and no other file may.
fn deletion_calls(text: &str) -> Vec<String> {
    [
        "remove_file",
        "remove_dir",
        "\"rm\"",
        "\"rmdir\"",
        "\"unlink\"",
    ]
    .into_iter()
    .filter(|call| text.contains(call))
    .map(str::to_string)
    .collect()
}

fn placeholders(text: &str) -> Vec<String> {
    placeholder_markers()
        .into_iter()
        .filter(|marker| text.contains(marker.as_str()))
        .collect()
}

/// A dependency whose name says it is a mock. Tests use real values, real folders and real
/// processes (AGENTS.md, "Shape").
fn mock_dependencies(cargo_toml: &str) -> Vec<String> {
    cargo_toml
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, _)| key.trim().to_string())
        .filter(|key| key.to_ascii_lowercase().contains("mock"))
        .collect()
}

fn is_code(path: &str) -> bool {
    [".rs", ".sh", ".yml", ".yaml", ".toml"]
        .iter()
        .any(|kind| path.ends_with(kind))
}

#[test]
fn every_detector_flags_its_sample() {
    assert!(em_dashes("a \u{2014} b"));
    assert!(!em_dashes("a - b"));
    assert_eq!(
        deletion_calls("std::fs::remove_dir_all(p); Command::new(\"rm\")"),
        ["remove_dir", "\"rm\""]
    );
    assert_eq!(deletion_calls("trash(p)"), Vec::<String>::new());
    assert_eq!(
        placeholders(&format!("// {}: later", ["TO", "DO"].concat())).len(),
        1
    );
    assert_eq!(
        placeholders(&format!("{}]\nfn t() {{}}", ["#[", "ignore"].concat())).len(),
        1
    );
    assert_eq!(placeholders("fn done() {}"), Vec::<String>::new());
    assert_eq!(
        mock_dependencies("[dev-dependencies]\nmockall = \"0.13\"\nserde = \"1\""),
        ["mockall"]
    );
}

#[test]
fn no_file_this_repository_wrote_carries_an_em_dash() {
    let offenders = common::offenders(
        |path| !VENDORED.contains(&path),
        |_, text| {
            em_dashes(text)
                .then(|| "an em dash".to_string())
                .into_iter()
                .collect()
        },
    );
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn coldframe_s_own_code_deletes_nothing() {
    let offenders = common::offenders(
        |path| path.starts_with("src/"),
        |_, text| deletion_calls(text),
    );
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn only_prune_moves_files() {
    let moving = |text: &str| {
        let calls = ["/usr/bin/trash", "fs::rename", "/bin/mv"];
        calls
            .into_iter()
            .filter(|call| text.contains(call))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let prune = fs::read_to_string("src/edge/prune.rs").expect("src/edge/prune.rs is missing");
    assert_eq!(moving(&prune), ["/usr/bin/trash", "fs::rename"]);
    let offenders = common::offenders(
        |path| path.starts_with("src/") && path != "src/edge/prune.rs",
        |_, text| moving(text),
    );
    assert_eq!(offenders, Vec::<String>::new());
}

/// Every GitHub address a text names, and every way it could ask for more than an answer.
fn github_calls(text: &str) -> Vec<String> {
    let marks = [
        "\"gh\"",
        "repos/",
        "api.github.com",
        "\"--field",
        "\"-f",
        "\"-F",
        "\"--input",
    ];
    let counted = marks.iter().map(|mark| (text.matches(mark).count(), mark));
    counted
        .filter(|(count, _)| *count > 0)
        .map(|(count, mark)| format!("{count} {mark}"))
        .collect()
}

#[test]
fn only_one_file_calls_github_and_only_to_read_two_lists() {
    let door = fs::read_to_string("src/edge/github.rs").expect("src/edge/github.rs is missing");
    assert_eq!(github_calls(&door), ["1 \"gh\"", "2 repos/"]);
    assert!(door.contains(r#"["api", "--method", "GET"]"#));
    let offenders = common::offenders(
        |path| path.starts_with("src/") && path != "src/edge/github.rs",
        |_, text| github_calls(text),
    );
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn no_code_carries_a_placeholder_or_a_skipped_test() {
    let offenders = common::offenders(is_code, |_, text| placeholders(text));
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn no_dependency_is_a_mock() {
    let cargo = fs::read_to_string("Cargo.toml").expect("Cargo.toml is missing");
    assert_eq!(mock_dependencies(&cargo), Vec::<String>::new());
}
