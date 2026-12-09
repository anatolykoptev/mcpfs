mod fs;

use std::ffi::OsString;
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};
use fuser::MountOption;
use mcpfs_vfs::{Vfs, parse_mount};
use tokio::runtime::Runtime;

const USAGE: &str = "\
mcpfs-fusefs mount SERVER_URI MOUNTPOINT [--resource URI]... [--bearer-token-file PATH] [-- PROGRAM ARG...]
mcpfs-fusefs mount MOUNTPOINT [--tool-timeout SECS] --server NAME URI [--resource URI]... [--tool-timeout SECS] [--exclude-tool NAME]... [--bearer-token-file PATH | --bearer-token-env VAR] [--command PROGRAM ARG...] [--server NAME URI ...]...

In a named mount, --command consumes arguments up to the next --server.

--bearer-token-file PATH reads the token from a file (mode 0600, owned by the running user) on every
request, so a rotated token needs no remount. Prefer it to --bearer-token-env: an environment variable
is inherited by every child process and readable through /proc/PID/environ.

--tool-timeout SECS bounds one tool call (default 5, as upstream; 1 to 3600). Before the first --server
it is the default for every server; after a server's URI it overrides that server.

--exclude-tool NAME (repeatable, per server) keeps a tool out of the mount: it is not listed, searchable
or invocable. A name the server does not list is reported on stderr.";

fn mount(args: &[OsString]) -> Result<bool> {
    let (mountpoint, servers) = parse_mount(args)?;
    ensure!(
        mountpoint.is_dir(),
        "mountpoint must be an existing directory"
    );
    let rt = Runtime::new()?;
    let helper = std::env::current_exe()?;
    let (vfs, sessions) = rt.block_on(Vfs::connect(servers, &helper, None))?;
    let fs = fs::Mount::new(vfs, rt.handle().clone());
    let mounted = fuser::mount2(
        fs,
        mountpoint,
        &[
            MountOption::FSName("mcpfs".into()),
            MountOption::RO,
            MountOption::DefaultPermissions,
            MountOption::NoDev,
            MountOption::NoSuid,
            MountOption::Exec,
        ],
    );
    let stopped = rt.block_on(sessions.shutdown());
    mounted.context("mounting FUSE filesystem")?;
    stopped?;
    Ok(true)
}

fn run() -> Result<bool> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [op, rest @ ..] if op == "mount" => mount(rest),
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            Ok(true)
        }
        _ => mcpfs::run_helper(&args),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("mcpfs-fusefs: {e:#}");
            ExitCode::FAILURE
        }
    }
}
