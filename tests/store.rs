// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
use std::fs;
use std::path::Path;

use caiy::store::{Document, Section, collect, digest_of};
use tempfile::TempDir;

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, text).expect("write fixture file");
}

fn valid_document(name: &str) -> String {
    format!(
        "+++\nname = \"{name}\"\ndescription = \"what this document holds\"\ndate = \"2026-12-21\"\n+++\n\n# {name}\n\nThe body.\n"
    )
}

fn yard() -> TempDir {
    TempDir::new().expect("create temporary directory")
}

#[test]
fn parses_valid_document() {
    let dir = yard();
    let path = dir.path().join("reasons/sample-decision.md");
    write(
        &path,
        "+++\nname = \"sample-decision\"\ndescription = \"a decision worth keeping\"\ndate = \"2026-12-21\"\nsupersedes = \"older-decision\"\n+++\n\n# Sample decision\n\nBecause.\n",
    );

    let document = Document::load(&path).expect("load valid document");
    assert_eq!(document.name, "sample-decision");
    assert_eq!(document.description, "a decision worth keeping");
    assert_eq!(document.date.as_deref(), Some("2026-12-21"));
    assert_eq!(document.supersedes.as_deref(), Some("older-decision"));
    assert_eq!(document.section, Section::Reasons);
    assert_eq!(document.body, "\n# Sample decision\n\nBecause.\n");
    assert_eq!(document.path, path);
}

#[test]
fn collect_inventories_governed_folders() {
    let dir = yard();
    let root = dir.path();
    write(&root.join("reasons/one.md"), &valid_document("one"));
    write(&root.join("plans/two.md"), &valid_document("two"));
    write(&root.join("house/three.md"), &valid_document("three"));
    write(&root.join("notes.md"), "not governed\n");
    write(&root.join("foo/bar.md"), "not governed either\n");

    let entries = collect(root).expect("collect governed documents");
    let keys: Vec<(&str, &str)> = entries
        .iter()
        .map(|entry| (entry.section.dir_name(), entry.name.as_str()))
        .collect();
    assert_eq!(
        keys,
        vec![("house", "three"), ("plans", "two"), ("reasons", "one")]
    );

    for entry in &entries {
        assert_eq!(entry.sha256.len(), 64, "sha256 is 64 characters");
        assert!(
            entry
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "sha256 is lowercase hex: {:?}",
            entry.sha256
        );
        let path = root
            .join(entry.section.dir_name())
            .join(format!("{}.md", entry.name));
        assert_eq!(entry.bytes, fs::metadata(&path).expect("metadata").len());
        assert_eq!(entry.date.as_deref(), Some("2026-12-21"));
    }
}

#[test]
fn rejects_unknown_field() {
    let text = "+++\nname = \"doc\"\ndescription = \"summary\"\nowner = \"someone\"\n+++\n\nbody\n";
    let error = Document::parse(Section::Plans, "doc", text).expect_err("unknown field rejected");
    let message = format!("{error:#}");
    assert!(message.contains("doc"), "error names the stem: {message}");
    assert!(
        message.contains("owner"),
        "error names the field: {message}"
    );
}

#[test]
fn rejects_name_stem_mismatch() {
    let text = "+++\nname = \"other\"\ndescription = \"summary\"\n+++\n\nbody\n";
    let error = Document::parse(Section::Plans, "doc", text).expect_err("mismatch rejected");
    assert!(format!("{error:#}").contains("doc"));
}

#[test]
fn rejects_missing_frontmatter() {
    let text = "# just markdown\n\nbody\n";
    let error = Document::parse(Section::Plans, "doc", text).expect_err("missing opener rejected");
    assert!(format!("{error:#}").contains("doc"));

    let no_block = "name = \"doc\"\ndescription = \"summary\"\n\nbody\n";
    let error = Document::parse(Section::Plans, "doc", no_block).expect_err("no block rejected");
    assert!(format!("{error:#}").contains("doc"));
}

#[test]
fn rejects_unterminated_frontmatter() {
    let text = "+++\nname = \"doc\"\ndescription = \"summary\"\n\nbody\n";
    let error = Document::parse(Section::Plans, "doc", text).expect_err("unterminated rejected");
    assert!(format!("{error:#}").contains("doc"));
}

#[test]
fn rejects_empty_body() {
    let text = "+++\nname = \"doc\"\ndescription = \"summary\"\n+++\n\n\n   \n";
    let error = Document::parse(Section::Plans, "doc", text).expect_err("empty body rejected");
    assert!(format!("{error:#}").contains("doc"));
}

#[test]
fn rejects_multiline_description() {
    // An escaped newline parses as TOML, so the single-line rule is what rejects it.
    let text = "+++\nname = \"doc\"\ndescription = \"first line\\nsecond line\"\n+++\n\nbody\n";
    let error =
        Document::parse(Section::Plans, "doc", text).expect_err("multiline description rejected");
    let message = format!("{error:#}");
    assert!(message.contains("doc"), "error names the stem: {message}");
    assert!(
        message.contains("description"),
        "error names the field: {message}"
    );
}

#[test]
fn rejects_bad_date() {
    for date in ["2026/12/21", "21-12-2026"] {
        let text = format!(
            "+++\nname = \"doc\"\ndescription = \"summary\"\ndate = \"{date}\"\n+++\n\nbody\n"
        );
        let error =
            Document::parse(Section::Plans, "doc", &text).expect_err("bad date shape rejected");
        let message = format!("{error:#}");
        assert!(message.contains("doc"), "error names the stem: {message}");
        assert!(message.contains("date"), "error names the field: {message}");
    }
}

#[test]
fn rejects_uppercase_name() {
    let text = "+++\nname = \"Doc\"\ndescription = \"summary\"\n+++\n\nbody\n";
    let error = Document::parse(Section::Plans, "Doc", text).expect_err("uppercase name rejected");
    let message = format!("{error:#}");
    assert!(message.contains("Doc"), "error names the stem: {message}");
    assert!(message.contains("name"), "error names the field: {message}");
}

#[test]
fn collect_aborts_on_first_bad_document() {
    let dir = yard();
    let root = dir.path();
    write(&root.join("reasons/good.md"), &valid_document("good"));
    write(
        &root.join("plans/bad.md"),
        "+++\nname = \"bad\"\ndescription = \"\"\n+++\n\nbody\n",
    );

    let error = collect(root).expect_err("collect fails on an invalid document");
    assert!(format!("{error:#}").contains("bad"));
}

#[test]
fn collect_empty_root_is_empty() {
    let dir = yard();
    let entries = collect(dir.path()).expect("empty root collects");
    assert!(entries.is_empty());

    write(&dir.path().join("notes.md"), "not governed\n");
    let entries = collect(dir.path()).expect("ungoverned files collect");
    assert!(entries.is_empty());
}

#[test]
fn digest_of_streams_file() {
    let dir = yard();
    let path = dir.path().join("blob");
    write(&path, "hello");
    let (sha256, bytes) = digest_of(&path).expect("digest file");
    assert_eq!(bytes, 5);
    assert_eq!(sha256.len(), 64);
    assert!(
        sha256
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "sha256 is lowercase hex: {sha256:?}"
    );

    // The digest is content-addressed: same content, same digest; changed
    // content, changed digest. Never a hard-coded digest literal.
    let (again, _) = digest_of(&path).expect("digest file again");
    assert_eq!(sha256, again);
    write(&path, "hello!");
    let (changed, changed_bytes) = digest_of(&path).expect("digest changed file");
    assert_ne!(sha256, changed);
    assert_eq!(changed_bytes, 6);
}
