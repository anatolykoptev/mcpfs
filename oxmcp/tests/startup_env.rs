// Modified in OxMCP.
#![cfg(debug_assertions)]

use std::process::Command;

/// The real binary's startup removes both default-token variables from its environment, so no
/// process it spawns later (`mount_nfs`, `fusermount3`) inherits them.
#[test]
fn startup_removes_the_default_token_variables() {
    let output = Command::new(env!("CARGO_BIN_EXE_oxmcp"))
        .arg("__print-env-names")
        .env("OXMCP_BEARER_TOKEN", "synthetic-token")
        .env("MCPFS_BEARER_TOKEN", "synthetic-token")
        .env("OXMCP_TEST_CONTROL", "kept")
        .output()
        .unwrap();
    assert!(output.status.success());
    let names = String::from_utf8(output.stdout).unwrap();
    assert!(names.lines().any(|name| name == "OXMCP_TEST_CONTROL"));
    assert!(
        !names.contains("BEARER_TOKEN"),
        "token variable survived startup: {names}"
    );
}
