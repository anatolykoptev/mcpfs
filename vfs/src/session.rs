use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail, ensure};
use tokio::sync::watch;
use tokio::task::JoinSet;

use crate::token::TokenFile;
use crate::{mcp, tree};

const LEGACY_TOKEN_ENV: &str = "MCPFS_BEARER_TOKEN";

pub struct Server {
    name: Option<String>,
    uri: String,
    resources: Vec<String>,
    token_env: Option<String>,
    token_file: Option<TokenFile>,
    tool_timeout: Duration,
    exclude_tools: Vec<String>,
    command: Vec<OsString>,
}

impl Server {
    fn parse(
        name: Option<String>,
        uri: &OsStr,
        mut options: &[OsString],
        tool_timeout: Duration,
    ) -> Result<Self> {
        let uri = uri.to_str().context("server URI must be UTF-8")?.into();
        let command_flag = if name.is_some() { "--command" } else { "--" };
        let mut server = Self {
            name,
            uri,
            resources: Vec::new(),
            token_env: None,
            token_file: None,
            tool_timeout,
            exclude_tools: Vec::new(),
            command: Vec::new(),
        };
        while !options.is_empty() {
            match options {
                [flag, value, tail @ ..] if flag == "--resource" => {
                    let resource = value.to_str().context("resource URI must be UTF-8")?;
                    server.resources.push(resource.into());
                    options = tail;
                }
                [flag, value, tail @ ..]
                    if flag == "--bearer-token-env" && server.name.is_some() =>
                {
                    ensure!(
                        server.uri != "stdio://",
                        "--bearer-token-env is only valid for HTTP servers"
                    );
                    ensure!(server.token_env.is_none(), "duplicate --bearer-token-env");
                    ensure!(
                        server.token_file.is_none(),
                        "--bearer-token-file and --bearer-token-env are mutually exclusive"
                    );
                    let env = value
                        .to_str()
                        .context("environment variable name must be UTF-8")?;
                    ensure!(
                        !env.is_empty() && !env.contains(['=', '\0']),
                        "invalid bearer token environment variable name"
                    );
                    server.token_env = Some(env.into());
                    options = tail;
                }
                [flag, value, tail @ ..] if flag == "--bearer-token-file" => {
                    ensure!(
                        server.uri != "stdio://",
                        "--bearer-token-file is only valid for HTTP servers"
                    );
                    ensure!(server.token_file.is_none(), "duplicate --bearer-token-file");
                    ensure!(
                        server.token_env.is_none(),
                        "--bearer-token-file and --bearer-token-env are mutually exclusive"
                    );
                    ensure!(!value.is_empty(), "--bearer-token-file requires a path");
                    server.token_file = Some(TokenFile::new(value));
                    options = tail;
                }
                [flag, value, tail @ ..] if flag == "--exclude-tool" => {
                    let tool = value.to_str().context("tool name must be UTF-8")?;
                    ensure!(!tool.is_empty(), "--exclude-tool requires a tool name");
                    server.exclude_tools.push(tool.into());
                    options = tail;
                }
                [flag, value, tail @ ..] if flag == "--tool-timeout" => {
                    server.tool_timeout = parse_tool_timeout(value)?;
                    options = tail;
                }
                [flag, command @ ..] if flag == command_flag => {
                    ensure!(
                        !command.is_empty() || server.name.is_none(),
                        "--command requires a program"
                    );
                    server.command = command.to_vec();
                    break;
                }
                _ => bail!("expected MCP server options"),
            }
        }
        if server.name.is_some() {
            if server.uri == "stdio://" {
                ensure!(
                    !server.command.is_empty(),
                    "stdio:// requires --command PROGRAM [ARGS...]"
                );
            } else {
                ensure!(
                    server.command.is_empty(),
                    "--command is only valid for stdio://"
                );
            }
        }
        Ok(server)
    }

    pub(crate) fn tool_timeout(&self) -> Duration {
        self.tool_timeout
    }

    /// Fail at startup, before any network I/O, when the token file is unusable.
    /// Later requests read the file again, so a rotated token needs no remount.
    fn check_token_file(&self) -> Result<()> {
        if let Some(file) = &self.token_file {
            let label = self.name.as_deref().unwrap_or("MCP server");
            file.read()
                .map(drop)
                .with_context(|| format!("bearer token for {label}"))?;
        }
        Ok(())
    }

    fn bearer_token(&self) -> Result<Option<String>> {
        if self.token_file.is_some() {
            // The file is read per request; no copy of the token is held here.
            Ok(None)
        } else if let Some(env) = &self.token_env {
            let token =
                std::env::var(env).with_context(|| format!("reading bearer token from {env}"))?;
            ensure!(
                !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic()),
                "invalid bearer token in {env}"
            );
            Ok(Some(token))
        } else if self.name.is_none() && self.uri != "stdio://" {
            Ok(std::env::var(LEGACY_TOKEN_ENV).ok())
        } else {
            Ok(None)
        }
    }
}

/// Seconds, at least 1 and at most an hour: a typo must not turn into "never" or "instantly".
fn parse_tool_timeout(value: &OsStr) -> Result<Duration> {
    let secs = value
        .to_str()
        .and_then(|text| text.parse::<u64>().ok())
        .filter(|secs| (1..=3600).contains(secs))
        .context("--tool-timeout takes whole seconds from 1 to 3600")?;
    Ok(Duration::from_secs(secs))
}

pub fn parse_mount(args: &[OsString]) -> Result<(&Path, Vec<Server>)> {
    match args {
        [mount, flag, specs @ ..] if flag == "--server" => {
            parse_named(mount, specs, mcp::DEFAULT_TOOL_TIMEOUT)
        }
        // MOUNT --tool-timeout SECS --server ...: the default for every server that sets none.
        [mount, flag, secs, server, specs @ ..]
            if flag == "--tool-timeout" && server == "--server" =>
        {
            parse_named(mount, specs, parse_tool_timeout(secs)?)
        }
        [uri, mount, options @ ..] => Ok((
            Path::new(mount),
            vec![Server::parse(
                None,
                uri,
                options,
                mcp::DEFAULT_TOOL_TIMEOUT,
            )?],
        )),
        _ => bail!("expected MCP server options"),
    }
}

fn parse_named<'a>(
    mount: &'a OsString,
    specs: &[OsString],
    tool_timeout: Duration,
) -> Result<(&'a Path, Vec<Server>)> {
    let mut names = HashSet::new();
    let mut servers = Vec::new();
    for spec in specs.split(|arg| arg == "--server") {
        let [name, uri, options @ ..] = spec else {
            bail!("--server requires NAME and URI");
        };
        let name = name.to_str().context("server name must be UTF-8")?;
        ensure!(!name.is_empty(), "server name must not be empty");
        ensure!(names.insert(name), "duplicate server name {name}");
        servers.push(Server::parse(
            Some(name.into()),
            uri,
            options,
            tool_timeout,
        )?);
    }
    Ok((Path::new(mount), servers))
}

struct StartupFailure {
    error: anyhow::Error,
    service: Option<Box<mcp::Session>>,
}

async fn start_server(
    server: Server,
    token: Option<String>,
    token_envs: &[String],
    mut cancelled: watch::Receiver<()>,
    helper: &Path,
    paths: tree::Paths,
) -> Result<(Option<String>, tree::Tree, mcp::Session), StartupFailure> {
    let label = server.name.as_deref().unwrap_or("MCP server");
    let connect = mcp::connect(
        &server.uri,
        &server.command,
        token.as_deref(),
        server.token_file.as_ref(),
        token_envs,
    );
    let service = tokio::select! {
        biased;
        _ = cancelled.changed() => Err(anyhow!("startup cancelled")),
        result = connect => result.with_context(|| format!("connecting to {label}")),
    }
    .map_err(|error| StartupFailure {
        error,
        service: None,
    })?;
    let discover = async {
        tokio::time::timeout(
            mcp::TIMEOUT,
            mcp::catalog(
                service.peer(),
                &server.resources,
                helper,
                paths,
                &server.exclude_tools,
            ),
        )
        .await?
    };
    let tree = tokio::select! {
        biased;
        _ = cancelled.changed() => Err(anyhow!("startup cancelled")),
        result = discover => result.with_context(|| format!("discovering {label}")),
    };
    match tree {
        Ok(tree) => Ok((server.name, tree, service)),
        Err(error) => Err(StartupFailure {
            error,
            service: Some(Box::new(service)),
        }),
    }
}

/// Keeps the MCP clients and their resource watchers alive for a mounted VFS.
pub struct Sessions(pub(crate) Vec<mcp::Session>);

impl Sessions {
    pub async fn shutdown(self) -> Result<()> {
        stop_servers(self.0).await
    }
}

async fn stop_servers(services: Vec<mcp::Session>) -> Result<()> {
    let mut pending = JoinSet::new();
    for service in services {
        pending.spawn(service.cancel());
    }
    let mut stopped = Ok(());
    while let Some(result) = pending.join_next().await {
        stopped = stopped.and(result.and_then(|result| result).map(|_| ()));
    }
    stopped.context("closing MCP sessions")
}

pub(crate) async fn start_servers(
    servers: Vec<Server>,
    helper: &Path,
) -> Result<(tree::Tree, Sessions)> {
    ensure!(!servers.is_empty(), "at least one MCP server is required");
    ensure!(
        servers.len() == 1 || servers.iter().all(|server| server.name.is_some()),
        "multiple MCP servers require names"
    );
    let paths = tree::Paths::for_mount(servers.len(), servers[0].name.is_some())?;
    let helper: Arc<Path> = Arc::from(helper);
    for server in &servers {
        server.check_token_file()?;
    }
    let tokens: Vec<_> = servers
        .iter()
        .map(Server::bearer_token)
        .collect::<Result<_>>()?;
    // The transport also removes the legacy global key from stdio children.
    let token_envs: Arc<[String]> = servers
        .iter()
        .filter_map(|server| server.token_env.clone())
        .collect();
    let (cancel, cancelled) = watch::channel(());
    let mut pending = JoinSet::new();
    for (index, ((server, token), paths)) in servers.into_iter().zip(tokens).zip(paths).enumerate()
    {
        let token_envs = token_envs.clone();
        let cancelled = cancelled.clone();
        let helper = helper.clone();
        pending.spawn(async move {
            (
                index,
                start_server(server, token, &token_envs, cancelled, &helper, paths).await,
            )
        });
    }
    let mut started = Vec::new();
    let mut failure = None;
    let mut incomplete = Vec::new();
    while let Some(result) = pending.join_next().await {
        let error = match result {
            Ok((index, Ok(server))) => {
                started.push((index, server));
                continue;
            }
            Ok((_, Err(StartupFailure { error, service }))) => {
                incomplete.extend(service.map(|service| *service));
                error
            }
            Err(error) => error.into(),
        };
        if failure.is_none() {
            failure = Some(error);
            cancel.send_replace(());
        }
    }
    if let Some(error) = failure {
        incomplete.extend(started.into_iter().map(|(_, (_, _, service))| service));
        let _ = stop_servers(incomplete).await;
        return Err(error);
    }
    // The merged tree records each backend by its position in the services slice.
    started.sort_unstable_by_key(|(index, _)| *index);
    let (mut catalogs, services): (Vec<_>, Vec<_>) = started
        .into_iter()
        .map(|(_, (name, tree, service))| ((name, tree), service))
        .unzip();
    let tree = if catalogs.len() == 1 && catalogs[0].0.is_none() {
        Ok(catalogs.pop().unwrap().1)
    } else {
        tree::Tree::merge(
            catalogs
                .into_iter()
                .map(|(name, tree)| (name.expect("server names in a named mount"), tree))
                .collect(),
        )
    };
    let tree = tree.and_then(|mut tree| {
        tree.add_search(&helper)?;
        Ok(tree)
    });
    match tree {
        Ok(tree) => {
            for service in &services {
                mcp::watch_resources(service);
            }
            Ok((tree, Sessions(services)))
        }
        Err(error) => {
            let _ = stop_servers(services).await;
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn failed_server_cancels_pending_startup() {
        let args = [
            "/mount",
            "--server",
            "unresponsive",
            "stdio://",
            "--command",
            "/bin/sh",
            "-c",
            "while IFS= read -r line; do :; done",
            "--server",
            "invalid",
            "bad://unsupported",
        ]
        .map(OsString::from);
        let (_, servers) = parse_mount(&args).unwrap();
        let error = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            start_servers(servers, Path::new("mcpfs")),
        )
        .await
        .expect("failure should cancel the unresponsive peer")
        .err()
        .expect("invalid endpoint must fail");
        assert_eq!(error.to_string(), "connecting to invalid");
    }

    #[test]
    fn mount_options_are_scoped_to_their_server() {
        let args = [
            "/mount",
            "--server",
            "local",
            "stdio://",
            "--resource",
            "file://a",
            "--command",
            "fixture",
            "--flag",
            "literal",
            "--server",
            "tools",
            "https://example.com/mcp",
            "--bearer-token-env",
            "MCP_REMOTE_TOKEN",
            "--resource",
            "file://b",
        ]
        .map(OsString::from);
        let (mountpoint, servers) = parse_mount(&args).unwrap();
        assert_eq!(mountpoint, Path::new("/mount"));
        let [local, remote] = servers.as_slice() else {
            panic!("expected two servers");
        };
        assert_eq!(local.name.as_deref(), Some("local"));
        assert_eq!(local.uri, "stdio://");
        assert_eq!(local.resources, ["file://a"]);
        assert_eq!(local.command, ["fixture", "--flag", "literal"]);
        assert_eq!(remote.name.as_deref(), Some("tools"));
        assert_eq!(remote.uri, "https://example.com/mcp");
        assert_eq!(remote.resources, ["file://b"]);
        assert_eq!(remote.token_env.as_deref(), Some("MCP_REMOTE_TOKEN"));
        assert!(remote.command.is_empty());
    }

    #[test]
    fn legacy_mount_options_keep_the_single_server_layout() {
        let args = [
            "stdio://",
            "/mount",
            "--resource",
            "file://a",
            "--",
            "fixture",
        ]
        .map(OsString::from);
        let (mountpoint, servers) = parse_mount(&args).unwrap();
        assert_eq!(mountpoint, Path::new("/mount"));
        assert_eq!(servers[0].name, None);
        assert_eq!(servers[0].resources, ["file://a"]);
        assert_eq!(servers[0].command, ["fixture"]);
    }

    #[test]
    fn named_mount_rejects_duplicate_names() {
        let args = [
            "/mount",
            "--server",
            "same",
            "https://example.com/mcp",
            "--server",
            "same",
            "https://example.com/mcp",
        ]
        .map(OsString::from);
        assert!(
            parse_mount(&args)
                .err()
                .unwrap()
                .to_string()
                .contains("duplicate server name")
        );
    }

    #[test]
    fn token_file_is_scoped_to_its_server_and_excludes_the_env_form() {
        let args = [
            "/mount",
            "--server",
            "a",
            "https://example.com/a",
            "--bearer-token-file",
            "/run/a.token",
            "--server",
            "b",
            "https://example.com/b",
            "--bearer-token-env",
            "B_TOKEN",
        ]
        .map(OsString::from);
        let (_, servers) = parse_mount(&args).unwrap();
        assert_eq!(
            servers[0].token_file.as_ref().map(|f| f.path()),
            Some(Path::new("/run/a.token"))
        );
        assert!(servers[0].token_env.is_none());
        assert!(servers[1].token_file.is_none());
        assert_eq!(servers[1].token_env.as_deref(), Some("B_TOKEN"));

        let single = [
            "https://example.com/mcp",
            "/mount",
            "--bearer-token-file",
            "/t",
        ]
        .map(OsString::from);
        assert!(parse_mount(&single).unwrap().1[0].token_file.is_some());

        for bad in [
            &[
                "/m",
                "--server",
                "a",
                "https://x/y",
                "--bearer-token-file",
                "/t",
                "--bearer-token-env",
                "E",
            ][..],
            &[
                "/m",
                "--server",
                "a",
                "https://x/y",
                "--bearer-token-env",
                "E",
                "--bearer-token-file",
                "/t",
            ],
            &[
                "/m",
                "--server",
                "a",
                "https://x/y",
                "--bearer-token-file",
                "/t",
                "--bearer-token-file",
                "/u",
            ],
            &[
                "/m",
                "--server",
                "a",
                "stdio://",
                "--bearer-token-file",
                "/t",
                "--command",
                "x",
            ],
        ] {
            let args: Vec<OsString> = bad.iter().map(OsString::from).collect();
            assert!(parse_mount(&args).is_err(), "{bad:?}");
        }
    }

    #[tokio::test]
    async fn unusable_token_file_fails_startup_naming_server_and_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("token");
        std::fs::write(&path, "hunter2hunter2\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let args: Vec<OsString> = [
            "/mount",
            "--server",
            "secured",
            // Nothing listens here: reaching the network would give a different error.
            "http://127.0.0.1:1/mcp",
            "--bearer-token-file",
            path.to_str().unwrap(),
        ]
        .into_iter()
        .map(OsString::from)
        .collect();
        let (_, servers) = parse_mount(&args).unwrap();
        let error = start_servers(servers, Path::new("mcpfs"))
            .await
            .err()
            .unwrap();
        let text = format!("{error:#}");
        assert!(text.contains("bearer token for secured"), "{text}");
        assert!(text.contains(path.to_str().unwrap()), "{text}");
        assert!(!text.contains("hunter2"), "{text}");
    }

    #[test]
    fn tool_timeout_defaults_to_five_seconds_and_is_set_per_server_or_for_all() {
        let timeouts = |args: &[&str]| {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            parse_mount(&args).map(|(_, servers)| {
                servers
                    .iter()
                    .map(|s| s.tool_timeout.as_secs())
                    .collect::<Vec<_>>()
            })
        };
        let s = "--server";
        assert_eq!(timeouts(&["/m", s, "a", "https://x/a"]).unwrap(), [5]);
        assert_eq!(
            timeouts(&[
                "/m",
                "--tool-timeout",
                "60",
                s,
                "a",
                "https://x/a",
                s,
                "b",
                "https://x/b",
                "--tool-timeout",
                "7"
            ])
            .unwrap(),
            [60, 7]
        );
        assert_eq!(
            timeouts(&["https://x/a", "/m", "--tool-timeout", "120"]).unwrap(),
            [120]
        );
        for bad in ["0", "-1", "abc", "3601", "1.5", ""] {
            assert!(
                timeouts(&["/m", s, "a", "https://x/a", "--tool-timeout", bad]).is_err(),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn exclude_tool_is_repeatable_and_scoped_to_its_server() {
        let args = [
            "/mount",
            "--server",
            "a",
            "https://x/a",
            "--exclude-tool",
            "one",
            "--exclude-tool",
            "two",
            "--server",
            "b",
            "https://x/b",
        ]
        .map(OsString::from);
        let (_, servers) = parse_mount(&args).unwrap();
        assert_eq!(servers[0].exclude_tools, ["one", "two"]);
        assert!(servers[1].exclude_tools.is_empty());
        let empty = [
            "/mount",
            "--server",
            "a",
            "https://x/a",
            "--exclude-tool",
            "",
        ]
        .map(OsString::from);
        assert!(parse_mount(&empty).is_err());
    }
}
