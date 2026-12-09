<!-- Modified in OxMCP. -->
# OxMCP

OxMCP mounts MCP servers as a read-only folder. Each tool becomes a command that you run from a shell, pipe into `jq` or call in a loop, so an agent reads only the part of a result it needs. Resources and skills are ordinary files that you open with normal tools.

- **Linux:** FUSE mount, or a virtio-fs share for a guest VM.
- **macOS:** the NFS client built into the system, with no kernel extension and no administrator rights. Needs macOS 26 or later.
- **Windows:** a native [WinFsp](https://winfsp.dev/) mount, built from source ([status](https://github.com/anatolykoptev/oxmcp/blob/main/docs/windows.md)).

## Install

```sh
brew install anatolykoptev/ox/oxmcp
```

Release archives for Linux (aarch64 and x86_64) and macOS (aarch64 and x86_64) are on the [Releases](https://github.com/anatolykoptev/oxmcp/releases) page. Unpack one and keep `oxmcp` and `oxmcp-tool` in the same directory. To build from source, use stable Rust: `cargo build --workspace --locked --release`.

## Quick start

Mount the public OpenAI docs server, run a tool, and unmount. The mount runs in the foreground, so use a second terminal for the other commands.

**Linux** (needs `fusermount3`):

```sh
mkdir -p ~/mcp && oxmcp mount https://developers.openai.com/mcp ~/mcp
~/mcp/tools/search_openai_docs --query 'Responses API streaming' --limit=1
fusermount3 -u ~/mcp
```

**macOS:**

```sh
mkdir -p ~/mcp && oxmcp mount https://developers.openai.com/mcp ~/mcp
~/mcp/tools/search_openai_docs --query 'Responses API streaming' --limit=1
umount ~/mcp
```

**Windows** (PowerShell, free drive letter):

```powershell
.\oxmcp.exe mount https://developers.openai.com/mcp M:
& 'M:\tools\search_openai_docs' --query 'Responses API streaming' --limit=1
```

Press Ctrl+C in the mounting terminal to unmount on Windows. Run `~/mcp/tools/<name> --help` for a tool's arguments, and `~/mcp/search 'streaming'` to find tools and resources by name or description.

## Mount options

`oxmcp mount --help` prints the full list. The main options:

| Option | What it does |
| --- | --- |
| `--server NAME URI` | Mounts several servers in one mount; each gets a directory `NAME/`. |
| `--command PROGRAM [ARGS...]` | Starts a local server for a `stdio://` URI in the named form. The single-server form is `stdio:// MOUNTPOINT -- PROGRAM [ARGS...]`. |
| `--resource URI` | Mounts a concrete resource from a template or an unlisted URI. |
| `--request-timeout SECONDS` | Deadline for each resource read and tool call. Default 5, at most 3600. Also settable per named server. |
| `--bearer-token-file PATH` | Reads an HTTP server's token from a private file on every request (Linux, macOS). |
| `--bearer-token-command PROGRAM` | Gets the token from a program, refreshed on expiry and after HTTP 401. |
| `--bearer-token-env VAR` | Reads the token from an environment variable (named form). Without any token option, a single server uses `OXMCP_BEARER_TOKEN`. |
| `--allow-tool PATTERN`, `--deny-tool PATTERN` | Mount only matching tools, or hide matching tools. Deny wins. Repeatable. |
| `--read-only-tools` | Mount only tools that the server marks `readOnlyHint`. |
| `--policy-command PROGRAM`, `--policy-timeout SECONDS` | Asks a program to allow or block each tool call. |

**Deprecated spellings.** `--tool-timeout` and `--exclude-tool` are aliases of `--request-timeout` and `--deny-tool`, and `MCPFS_BEARER_TOKEN` is an alias of `OXMCP_BEARER_TOKEN`. All three are removed in v0.5.0. The other pages use the current spellings. Details: [Linux](https://github.com/anatolykoptev/oxmcp/blob/main/docs/linux.md), [Security](https://github.com/anatolykoptev/oxmcp/blob/main/docs/security.md).

## Security model

- The volume is read-only; a tool on it can still change data on the server. Limit calls with `--allow-tool`, `--deny-tool`, `--read-only-tools` or `--policy-command`.
- A mounted server is trusted: its catalog is processed at mount time, and its output reaches your shell and agent as it is.
- A `stdio://` server runs with your user's privileges, and a local process that can run a mounted tool acts with the mount's credentials.
- OxMCP sends a bearer token only over `https://` or to a loopback host, and can read it from a file or a program, so you need not put it in an environment variable. The rules are in Security.

[Security](https://github.com/anatolykoptev/oxmcp/blob/main/docs/security.md) lists what is and is not confined.

## Documentation

- [Linux](https://github.com/anatolykoptev/oxmcp/blob/main/docs/linux.md): FUSE and virtio-fs, file layout and names, tool arguments, the invocation ABI.
- [macOS](https://github.com/anatolykoptev/oxmcp/blob/main/docs/macos.md): the NFS design, limits and tool calls.
- [Windows](https://github.com/anatolykoptev/oxmcp/blob/main/docs/windows.md): WinFsp mount, naming, limits.
- [Security](https://github.com/anatolykoptev/oxmcp/blob/main/docs/security.md): token sources, filters, the call policy, what is not confined.
- [Changes from upstream](https://github.com/anatolykoptev/oxmcp/blob/main/docs/changes-from-upstream.md) and [Licenses](https://github.com/anatolykoptev/oxmcp/blob/main/docs/licenses.md).
- [Contributing](https://github.com/anatolykoptev/oxmcp/blob/main/CONTRIBUTING.md) and the [full index](https://github.com/anatolykoptev/oxmcp/blob/main/docs/INDEX.md).

## Origins

OxMCP is based on [Xopoko/mcpmount](https://github.com/Xopoko/mcpmount), which started as a Windows port of [openai/mcpfs](https://github.com/openai/mcpfs) and keeps its Linux adapters and invocation ABI. OxMCP renames the crates and binaries and is an independent project. It is not affiliated with or endorsed by OpenAI. [NOTICE](NOTICE) names the origin of each part.

## License

OxMCP is licensed under the [Apache License, Version 2.0](LICENSE). The Windows executable `oxmcp.exe` statically links GPL-3.0 crates and is distributed under [GPL-3.0](https://github.com/anatolykoptev/oxmcp/blob/main/LICENSE-GPL-3.0.txt); [Licenses](https://github.com/anatolykoptev/oxmcp/blob/main/docs/licenses.md) has the full statement.
