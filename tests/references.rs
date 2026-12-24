//! The references every bed keeps (the garden's law, fit check F7): the core page within 150
//! lines, a one-line instruction file that imports it, the two documents, and every repository
//! path they cite resolving in the tree.

use std::fs;
use std::path::{Path, PathBuf};

/// The documents that describe the tree as it is now. The decision log is not one of them: a
/// decision may name a file that a later one removed.
const DOCUMENTS: [&str; 4] = [
    "AGENTS.md",
    "README.md",
    "docs/architecture.md",
    "docs/engineering.md",
];
const FILE_KINDS: [&str; 11] = [
    "md", "rs", "toml", "json", "yml", "yaml", "html", "sh", "css", "js", "lock",
];

/// The repository paths a document cites: backticked spans shaped like a path in this tree.
/// Another repository's path is written `owner/repo:path`, and the colon keeps it out. A span
/// with a placeholder such as `<id>` or a home folder such as `~/x` is not a path in the tree.
fn cited_paths(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (index, span) in text.split('`').enumerate() {
        if index % 2 == 0 || span.contains('\n') || span.is_empty() {
            continue;
        }
        let shaped = span.trim_end_matches('/').split('/').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        });
        let file_like = span.contains('/')
            || span
                .rsplit_once('.')
                .is_some_and(|(stem, kind)| !stem.is_empty() && FILE_KINDS.contains(&kind));
        if shaped && file_like && span != "." && span != ".." {
            found.push(span.to_string());
        }
    }
    found
}

/// The repository paths a document links to, without their `#section`.
fn linked_paths(text: &str) -> Vec<String> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .filter(|target| !target.contains("://"))
        .filter_map(|target| target.split('#').next())
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_core_page_holds_at_most_150_lines() {
    let text = fs::read_to_string("AGENTS.md").expect("AGENTS.md is missing");
    let lines = text.lines().count();
    assert!(lines <= 150, "AGENTS.md has {lines} lines");
}

#[test]
fn the_instruction_file_is_one_line_that_imports_the_core_page() {
    assert_eq!(
        fs::read_to_string("CLAUDE.md").expect("CLAUDE.md is missing"),
        "@AGENTS.md\n"
    );
}

#[test]
fn the_core_page_and_the_documents_exist() {
    for doc in DOCUMENTS.into_iter().chain(["docs/decisions.md"]) {
        assert!(Path::new(doc).is_file(), "{doc} is missing");
    }
}

#[test]
fn every_path_the_documents_cite_resolves_in_the_tree() {
    let mut missing = Vec::new();
    for doc in DOCUMENTS {
        let text = fs::read_to_string(doc).unwrap_or_else(|e| panic!("cannot read {doc}: {e}"));
        // A link resolves from its document's folder, a backticked path from the root.
        let folder = Path::new(doc).parent().expect("a document has a folder");
        let linked = linked_paths(&text).into_iter().map(|p| folder.join(p));
        let cited = cited_paths(&text).into_iter().map(PathBuf::from);
        for path in cited.chain(linked) {
            if !path.exists() {
                missing.push(format!("{doc} cites {}", path.display()));
            }
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

#[test]
fn a_cited_path_is_a_backticked_repository_path_never_another_repositorys() {
    let text = [
        "Read `AGENTS.md`, then `docs/architecture.md` and `src/`.",
        "Not paths: `trash`, `cargo test`, `## Tried`, `kind: [\"repository\"]`, `~/.config/coldframe/config.toml`,",
        "`jahala/plotplot:docs/ideas/coldframe.md`, `docs/preflight/<slice>.md`, `.rs`, `.`.",
    ]
    .join("\n");
    assert_eq!(
        cited_paths(&text),
        ["AGENTS.md", "docs/architecture.md", "src/"]
    );
}

#[test]
fn a_linked_path_is_a_relative_link_without_its_section() {
    let text = "[a](docs/x.md#shape), [b](#here), [c](https://example.com/y.md) and [d](LICENSE).";
    assert_eq!(linked_paths(text), ["docs/x.md", "LICENSE"]);
}
