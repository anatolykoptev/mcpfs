// Modified in mcpmount, a project based on openai/mcpfs.
// Modified in OxMCP.
#[cfg(windows)]
mod diagnostics;
#[cfg(windows)]
mod fs;
#[cfg(windows)]
mod mount;
#[cfg(windows)]
mod reparse;
#[cfg(windows)]
mod security;
#[cfg(windows)]
mod stop_pipe;

use std::process::ExitCode;

/// `--version` as the only argument prints the package version on every OS.
fn print_version_if_asked() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|arg| arg == "--version") && args.next().is_none() {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return true;
    }
    false
}

fn main() -> ExitCode {
    if print_version_if_asked() {
        return ExitCode::SUCCESS;
    }
    // Before any thread or child process exists: nothing spawned later may inherit the token.
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    oxmcp_vfs::take_token_env();
    mount()
}

#[cfg(windows)]
fn mount() -> ExitCode {
    if diagnostics::install().is_err() {
        return ExitCode::FAILURE;
    }
    match mount::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            diagnostics::report_at_exit(format_args!("oxmcp: {error:#}"));
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "macos")]
fn mount() -> ExitCode {
    match oxmcp::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            oxmcp::report_at_exit(format_args!("oxmcp: {error:#}"));
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "linux")]
fn mount() -> ExitCode {
    use std::io::Write;

    match oxmcp::run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            // As a tool helper, stderr may share a pipe with stdout that the reader has closed.
            let _ = writeln!(std::io::stderr().lock(), "oxmcp: {error:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn mount() -> ExitCode {
    eprintln!("oxmcp: supported on Linux, macOS and Windows");
    ExitCode::FAILURE
}
