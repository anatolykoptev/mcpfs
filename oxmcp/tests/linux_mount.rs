#![cfg(target_os = "linux")]
// Modified in mcpmount, a project based on openai/mcpfs.
// Modified in OxMCP.

use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

#[test]
#[ignore = "requires /dev/fuse and fusermount3"]
fn mounted_filesystem() -> Result<()> {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new("python3")
        .arg(package.join("tests/mounted.py"))
        .arg(env!("CARGO_BIN_EXE_oxmcp"))
        .arg("python3")
        .arg(package.join("../tests/mcp_server.py"))
        .status()?;
    ensure!(status.success(), "mounted filesystem check failed");
    Ok(())
}
