# oxmcp

MCP servers as a folder: every tool is a shell command and every resource is a file. The agent loads only what it reads.

This package installs the prebuilt `oxmcp` binary from the [GitHub release](https://github.com/anatolykoptev/oxmcp/releases) that matches the package version. The download is verified against the release's SHA-256 file before it is unpacked.

```sh
npm i -g oxmcp
oxmcp --version
oxmcp mount https://developers.openai.com/mcp ~/mcp
```

Platforms: macOS and Linux (glibc 2.35 or newer, so Ubuntu 22.04+, Debian 12+), arm64 and x86_64. Other platforms: `cargo install oxmcp` or see the [repository](https://github.com/anatolykoptev/oxmcp) for Windows. If install scripts are disabled (pnpm, `--ignore-scripts`), the binary is fetched on the first run, into the package directory or, when that is not writable, into `~/.cache/oxmcp/<version>` (`~/Library/Caches/oxmcp/<version>` on macOS). `OXMCP_DOWNLOAD_TIMEOUT_MS` (default 120000) bounds each download.

Docs and usage: https://github.com/anatolykoptev/oxmcp. License: Apache-2.0.
