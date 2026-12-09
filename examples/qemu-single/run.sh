#!/usr/bin/env bash
# Modified in OxMCP.
set -euo pipefail

# shellcheck source=examples/qemu.sh
source "$(dirname -- "$0")/../qemu.sh"

start_backend() {
    exec "$backend" --guest-helper /usr/local/bin/oxmcp-tool --uid 0 --gid 0 \
        stdio:// "$1" -- python3 "$server"
}

run_qemu_demo "$(dirname -- "$0")/guest.sh"
