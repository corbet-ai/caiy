// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
use std::process::Command;

#[test]
fn version_and_help_smoke() {
    let version = Command::new(env!("CARGO_BIN_EXE_caiy"))
        .arg("--version")
        .output()
        .expect("run caiy --version");
    assert!(version.status.success(), "caiy --version failed");
    let version_out = String::from_utf8_lossy(&version.stdout);
    assert!(
        version_out.starts_with(&format!("{} ", caiy::CRATE_NAME)),
        "unexpected --version output: {version_out:?}"
    );

    let help = Command::new(env!("CARGO_BIN_EXE_caiy"))
        .arg("--help")
        .output()
        .expect("run caiy --help");
    assert!(help.status.success(), "caiy --help failed");
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_out.contains("Yard"),
        "expected 'Yard' in --help output: {help_out:?}"
    );
    assert!(
        help_out.contains("check"),
        "expected 'check' in --help output: {help_out:?}"
    );
    assert!(
        help_out.contains("list"),
        "expected 'list' in --help output: {help_out:?}"
    );
}
