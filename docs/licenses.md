<!-- Modified in OxMCP. -->
# Licenses

Copyright (c) 2026 OpenAI. mcpfs is licensed under the [Apache License, Version 2.0](../LICENSE).

The changes in mcpmount, including the Windows and macOS adapters, are copyright (c) 2026 Xopoko and are licensed under the same license. Changes made in OxMCP are licensed under the same license. See [NOTICE](../NOTICE) for the origin of each part.

The Windows release executable `oxmcp.exe` statically links the [winfsp](https://crates.io/crates/winfsp) and [winfsp-sys](https://crates.io/crates/winfsp-sys) crates, which are licensed under GPL-3.0. That executable is therefore distributed under the GNU General Public License, version 3, in [LICENSE-GPL-3.0.txt](../LICENSE-GPL-3.0.txt). Each [release](https://github.com/anatolykoptev/oxmcp/releases) offers `oxmcp-VERSION-source.zip` next to the Windows zip: the source at the release tag with every Rust dependency vendored, from which the executables are built offline as described in [Release build](windows.md#release-build). `oxmcp.exe` and that source taken as a whole are distributed under GPL-3.0, and the oxmcp code in it keeps its Apache 2.0 license. Both zips include `THIRD-PARTY-NOTICES.txt` with the licenses of the Rust crates the executables are built from, and every vendored crate keeps its own license files in the source zip. The vendored `winfsp-sys` crate ships WinFsp DLLs, import libraries and headers, and that file links their WinFsp source release. `oxmcp-tool.exe` does not link GPL code.

The macOS executables link no GPL code. They include a modified copy of [nfs3_server](https://github.com/Vaiz/nfs3), licensed under the BSD 3-Clause License in [third_party/nfs3_server/LICENSE](../third_party/nfs3_server/LICENSE). The macOS zip includes `THIRD-PARTY-NOTICES.txt` for the crates it is built from.

WinFsp - Windows File System Proxy, Copyright (C) Bill Zissimopoulos, [github.com/winfsp/winfsp](https://github.com/winfsp/winfsp). It is installed separately under its own license.
