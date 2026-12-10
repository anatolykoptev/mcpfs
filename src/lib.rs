#![cfg(any(target_os = "linux", target_os = "macos"))]
// Modified in mcpmount, a project based on openai/mcpfs.
// Modified in OxMCP.

use std::ffi::OsString;
use std::path::Path;

use anyhow::{Result, bail};

const USAGE: &str = "\
oxmcp-tool invoke TOOL_PATH [--pretty] [--no-spill] [JSON_OBJECT | -]
oxmcp-tool search SEARCH_SCRIPT [--tools] [--resources] [--skills] [TERM...]";

/// Run the helper commands used by generated tool and search scripts.
pub fn run_helper(args: &[OsString]) -> Result<bool> {
    match args {
        [op, file, rest @ ..] if op == "invoke" => oxmcp_ioctl::invoke_cli(Path::new(file), rest),
        [op, file, rest @ ..] if op == "search" => oxmcp_vfs::search_script(Path::new(file), rest),
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            Ok(true)
        }
        _ => bail!("{USAGE}"),
    }
}
