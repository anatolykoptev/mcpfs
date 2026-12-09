<!-- Modified in OxMCP. -->
# Changes from upstream

Through mcpmount, OxMCP changes openai/mcpfs at commit [48b359f](https://github.com/openai/mcpfs/commit/48b359f59fb58b7d679594d42dadaa205fd2e62c) as follows. Fixes taken from open upstream pull requests link to them.

Windows only:

- `oxmcp` mounts servers on a drive letter or a new directory. `oxmcp unmount PID` stops a mount started in the background.
- `oxmcp-tool.exe` is the tool and search shim. Tools run through the DeviceIoControl ABI described in [docs/windows.md](windows.md).
- Names are made safe for Windows. Stdio servers are found through `PATH` and `PATHEXT` and run in a Job Object, so the whole process tree stops on unmount.
- `scripts/release-windows` builds the Windows zip and the source zip of a release.
- A stdio request cancelled before it was written is dropped from the write queue. A request already being written is followed by its cancellation.

macOS only:

- `oxmcp` mounts servers through the system NFS client. It serves a read-only NFSv3 export over a private Unix socket, as described in [docs/macos.md](macos.md). `oxmcp unmount PID` stops a mount started in the background.
- `oxmcp-tool` calls tools through lookups and reads on the mount instead of ioctl, so the Linux tool scripts and search work unchanged.
- The stdio transport handles cancellation as on Windows and runs the server in its own process group. Unmounting stops the processes left in that group.
- `third_party/nfs3_server` is a modified copy of nfs3_server 0.11.1. Its changes are listed in its MODIFICATIONS.md.
- `scripts/release-macos` builds the macOS zip of a release.

Shared code, which also changes Linux:

- Every mount command and `scripts/mount` accept `--request-timeout SECONDS`. The default stays 5 seconds. A missing, invalid or repeated value is rejected. A named server can set its own deadline among its options. In 0.2.0 that position set the deadline for the whole mount. Per-server deadlines are from [openai/mcpfs#31](https://github.com/openai/mcpfs/pull/31), for [openai/mcpfs#29](https://github.com/openai/mcpfs/issues/29).
- The request deadline also covers sending the request. A tool call, resource read or subscription returns at the deadline even when a stdio server stops reading its input. If the client has already queued a tool call or resource read, a timeout tries to send its cancellation in the background for up to 2 seconds.
- Startup handles a `server/discover` reply that arrives after the fallback to `initialize`. Only stdio reuses it to finish the handshake, as described in [Mount multiple servers](linux.md#mount-multiple-servers). When connection negotiation fails, a late `server/discover` error is added to its diagnostic, and closing the failed connection takes at most 3 seconds.
- Stopping a stdio server allows 3 seconds in total for closing its transport and for the process to exit, then kills the process. Upstream waits for the transport to close without a time limit.
- `search --help` reports a failed write to stdout as an error instead of panicking. Diagnostics from the shared VFS core ignore a closed stderr. The FUSE and virtio-fs adapters print as upstream, except that `oxmcp` on Linux, like `oxmcp-tool`, ignores a closed stderr when it prints the error it exits with.
- A server that declares the skills extension with empty settings mounts with `directoryRead` treated as false. Upstream panics during discovery.
- `.gitattributes` checks out text files with LF line endings, so the bash scripts also work from a Windows checkout.
- A resource read or tool call whose caller stops waiting, for example after an interrupted read, is cancelled as after a timeout. No cancellation is sent if the response has already arrived. The resource cache forgets a read that all its callers abandoned.
- A tool call clears the server's resource cache however it ends, including when its caller stops waiting. From [openai/mcpfs#19](https://github.com/openai/mcpfs/pull/19).
- `search` exits with status 0 when its reader closes the pipe while it prints matches, for example in `search query | head -1`. From [openai/mcpfs#13](https://github.com/openai/mcpfs/pull/13).
- Search matches a resource by its full URI as well as by its name, including after the resource moved to `~value`. From [openai/mcpfs#9](https://github.com/openai/mcpfs/pull/9).
- The tool helper flushes the result it prints, so a failed write changes its exit status. From [openai/mcpfs#6](https://github.com/openai/mcpfs/pull/6).
- When a tool's named options are derived from its schema, a local `$ref` is percent-decoded before the JSON Pointer lookup. From [openai/mcpfs#21](https://github.com/openai/mcpfs/pull/21).
- The HTTP transport matches the JSON and SSE media types of a response exactly and case-insensitively, with parameters allowed. From [openai/mcpfs#14](https://github.com/openai/mcpfs/pull/14).
- A `nextCursor` that is neither a string nor null fails the listing instead of ending it. From [openai/mcpfs#18](https://github.com/openai/mcpfs/pull/18).
- `--bearer-token-command PROGRAM` gets an HTTP server's bearer token from a program, keeps it until it expires and renews it after an HTTP 401, as described in [Bearer token command](security.md#bearer-token-command). From [openai/mcpfs#26](https://github.com/openai/mcpfs/pull/26).
- `--policy-command PROGRAM` lets a program allow or block each tool call, as described in [Tool call policy](security.md#tool-call-policy). Use `--policy-timeout SECONDS` to change the 5-second limit. The policy command comes from [openai/mcpfs#25](https://github.com/openai/mcpfs/pull/25).
- Per-server [tool filters](security.md#tool-filters) control which tools appear on the mount.
- A tool error or protocol error prints its result to stderr instead of stdout, so a filter such as `jq` or `grep` in a pipeline never takes it for data. The exit status stays 1.
- The single-server form rejects `stdio://` without `-- PROGRAM` and a `--` after an HTTP URI, as the named form does. From [openai/mcpfs#17](https://github.com/openai/mcpfs/pull/17).
- A resource read whose bytes are unchanged keeps the MIME type of the previous read when the server omits it. From [openai/mcpfs#16](https://github.com/openai/mcpfs/pull/16).
- Named options are derived from a tool schema whose root is a local `$ref` and from `allOf` branches with compatible types. From [openai/mcpfs#23](https://github.com/openai/mcpfs/pull/23) and [openai/mcpfs#24](https://github.com/openai/mcpfs/pull/24).
- A tool whose schema declares no properties but accepts an empty object can be called without input, as described in [Tool arguments](linux.md#tool-arguments). Its help shows the bare call next to named options. From [openai/mcpfs#20](https://github.com/openai/mcpfs/pull/20) and [openai/mcpfs#22](https://github.com/openai/mcpfs/pull/22). Unlike [openai/mcpfs#20](https://github.com/openai/mcpfs/pull/20), a schema with declared optional properties still needs explicit input.
- rmcp is updated from 3.6.0 to 3.12.1, which no longer depends on `chrono`. OxMCP keeps its own HTTP response limits on every path and leaves automatic replacement of expired HTTP sessions off, so an expired session never replays a tool call. The one retry is the HTTP 401 retry after `--bearer-token-command` renews the token ([Bearer token command](security.md#bearer-token-command)). A tool reply without `content` prints `[]`, as with rmcp's own client. As with 3.6.0, a server's SSE `retry` interval is at least one second, and an SSE reconnect that still gets HTTP 401 after `--bearer-token-command` renewed the token keeps retrying with backoff. From [openai/mcpfs#33](https://github.com/openai/mcpfs/pull/33).
- The test MCP server has extra modes behind explicit flags.

Linux adapters, scripts and examples:

- `oxmcp mount --help`, `scripts/mount --help` and `scripts/unmount --help` print usage without mounting or unmounting. `oxmcp unmount --help` does the same on Windows and macOS. From [openai/mcpfs#5](https://github.com/openai/mcpfs/pull/5) and [openai/mcpfs#12](https://github.com/openai/mcpfs/pull/12).
- A local FUSE mount writes the Bash it found at mount time into the tool scripts' first line, so tools also work on systems without `/bin/bash`, such as NixOS. It uses `/bin/bash` when that exists and otherwise the first `bash` on `PATH`. If it finds neither, the mount still starts and scripts keep `/bin/bash`. virtio-fs scripts keep `/bin/bash`. From [openai/mcpfs#32](https://github.com/openai/mcpfs/pull/32), for [openai/mcpfs#30](https://github.com/openai/mcpfs/issues/30).
- `oxmcp-virtiofs` names the option whose value is missing in `--uid` and `--gid` errors, and accepts tool ioctls from 32-bit guests that set the compat flag. From [openai/mcpfs#7](https://github.com/openai/mcpfs/pull/7) and [openai/mcpfs#8](https://github.com/openai/mcpfs/pull/8).
- The QEMU demos use `-cpu max` and 1 GiB of memory. The FUSE demo checks its prerequisites before building, and the Cargo demo targets fail when their executable is missing or ambiguous. From [openai/mcpfs#28](https://github.com/openai/mcpfs/pull/28), for [openai/mcpfs#27](https://github.com/openai/mcpfs/issues/27), [openai/mcpfs#10](https://github.com/openai/mcpfs/pull/10) and [openai/mcpfs#11](https://github.com/openai/mcpfs/pull/11).

Modified upstream source and manifest files carry a one-line notice, and files changed in OxMCP add `Modified in OxMCP.` `Cargo.lock` is generated, and this page describes the changes to the shared code.
