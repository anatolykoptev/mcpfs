// Modified in OxMCP.
#![cfg(unix)]

use std::process::Command;

/// One test per process: it edits the process environment before any thread of its own exists.
#[test]
fn take_token_env_keeps_the_token_out_of_the_environment_and_of_children() {
    for name in ["OXMCP_BEARER_TOKEN", "MCPFS_BEARER_TOKEN"] {
        // SAFETY: the only test in this binary; the harness thread runs nothing else.
        unsafe { std::env::set_var(name, "secret-value-for-test") };
    }
    oxmcp_vfs::take_token_env();
    for name in ["OXMCP_BEARER_TOKEN", "MCPFS_BEARER_TOKEN"] {
        assert!(std::env::var_os(name).is_none(), "{name} still set");
    }
    let output = Command::new("env").output().unwrap();
    let env = String::from_utf8_lossy(&output.stdout);
    assert!(
        !env.contains("BEARER_TOKEN"),
        "a child inherited a token variable"
    );
    assert!(!env.contains("secret-value-for-test"));
}
