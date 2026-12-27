// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, text).expect("write fixture file");
}

fn valid_document(name: &str, description: &str) -> String {
    format!(
        "+++\nname = \"{name}\"\ndescription = \"{description}\"\ndate = \"2026-12-21\"\n+++\n\n# {name}\n\nThe body.\n"
    )
}

fn caiy() -> Command {
    Command::new(env!("CARGO_BIN_EXE_caiy"))
}

fn yard() -> TempDir {
    TempDir::new().expect("create temporary directory")
}

#[test]
fn check_ok_on_valid_store() {
    let dir = yard();
    write(
        &dir.path().join("reasons/one.md"),
        &valid_document("one", "first reason"),
    );
    write(
        &dir.path().join("plans/two.md"),
        &valid_document("two", "second plan"),
    );

    let output = caiy()
        .args(["check", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy check");
    assert!(
        output.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok: 2 documents\n");
}

#[test]
fn check_empty_store_is_ok() {
    let dir = yard();
    let output = caiy()
        .args(["check", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy check on empty dir");
    assert!(
        output.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok: 0 documents\n");
}

#[test]
fn check_fails_on_invalid_document() {
    let dir = yard();
    write(
        &dir.path().join("reasons/good.md"),
        &valid_document("good", "valid reason"),
    );
    write(
        &dir.path().join("plans/bad-doc.md"),
        "+++\nname = \"bad-doc\"\ndescription = \"has unknown field\"\nowner = \"someone\"\n+++\n\n# bad-doc\n\nBody.\n",
    );

    let output = caiy()
        .args(["check", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy check on invalid store");
    assert!(!output.status.success(), "expected non-zero exit");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("bad-doc"),
        "expected stderr to name bad-doc, got: {stderr:?}"
    );
}

#[test]
fn list_prints_entries_in_order() {
    let dir = yard();
    let plan_path = dir.path().join("plans/z-plan.md");
    let reason_path = dir.path().join("reasons/a-reason.md");
    write(&plan_path, &valid_document("z-plan", "plan summary"));
    write(&reason_path, &valid_document("a-reason", "reason summary"));

    let output = caiy()
        .args(["list", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy list");
    assert!(
        output.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "expected 2 lines, got: {stdout:?}");

    let expected = [
        ("plans/z-plan", &plan_path, "plan summary"),
        ("reasons/a-reason", &reason_path, "reason summary"),
    ];
    for (line, (key, path, desc)) in lines.iter().zip(expected.iter()) {
        assert!(
            line.starts_with(&format!("{key}  ")),
            "expected line to start with '{key}  ', got: {line:?}"
        );
        let parts: Vec<&str> = line.split("  ").collect();
        assert_eq!(parts.len(), 4, "expected 4 columns, got: {parts:?}");
        assert_eq!(parts[0], *key);
        assert_eq!(parts[1].len(), 64, "sha256 must be 64 hex chars");
        assert!(
            parts[1]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "sha256 must be lowercase hex: {:?}",
            parts[1]
        );
        let expected_bytes = fs::metadata(path).expect("metadata").len().to_string();
        assert_eq!(parts[2], expected_bytes);
        assert_eq!(parts[3], *desc);
    }
}

#[test]
fn list_empty_prints_nothing() {
    let dir = yard();
    let output = caiy()
        .args(["list", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy list on empty dir");
    assert!(
        output.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.is_empty(),
        "expected empty stdout, got: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn list_fails_on_invalid_document() {
    let dir = yard();
    write(
        &dir.path().join("plans/bad-doc.md"),
        "+++\nname = \"bad-doc\"\ndescription = \"has unknown field\"\nowner = \"someone\"\n+++\n\n# bad-doc\n\nBody.\n",
    );

    let output = caiy()
        .args(["list", "--root"])
        .arg(dir.path())
        .output()
        .expect("run caiy list on invalid store");
    assert!(!output.status.success(), "expected non-zero exit");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("bad-doc"),
        "expected stderr to name bad-doc, got: {stderr:?}"
    );
}

#[test]
fn check_and_list_fail_on_missing_root() {
    let dir = yard();
    let missing = dir.path().join("missing-root");

    let check = caiy()
        .args(["check", "--root"])
        .arg(&missing)
        .output()
        .expect("run caiy check on missing root");
    assert!(!check.status.success(), "expected non-zero exit for check");
    assert!(!String::from_utf8_lossy(&check.stdout).contains("ok: 0 documents"));

    let list = caiy()
        .args(["list", "--root"])
        .arg(&missing)
        .output()
        .expect("run caiy list on missing root");
    assert!(!list.status.success(), "expected non-zero exit for list");
}

#[test]
fn list_uses_yard_section_under_ancestor_named_plans() {
    let dir = yard();
    let root = dir.path().join("plans/my-yard");
    write(
        &root.join("reasons/one.md"),
        &valid_document("one", "reason summary"),
    );

    let output = caiy()
        .args(["list", "--root"])
        .arg(&root)
        .output()
        .expect("run caiy list");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.starts_with("reasons/one  "),
        "expected reasons/one, got: {stdout:?}"
    );
}
