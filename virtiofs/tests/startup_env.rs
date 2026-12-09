// Modified in OxMCP.
#![cfg(all(target_os = "linux", debug_assertions))]

use std::process::Command;

#[test]
fn startup_removes_the_default_token_variables() {
    let output = Command::new(env!("CARGO_BIN_EXE_oxmcp-virtiofs"))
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
