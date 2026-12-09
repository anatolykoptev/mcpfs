#!/bin/busybox sh
# Modified in OxMCP.
# shellcheck shell=sh
set -eu
export PATH=/bin:/usr/local/bin

trap 'echo OXMCP_DEMO_FAILED; busybox poweroff -f' EXIT
busybox mount -t proc proc /proc
busybox mount -t sysfs sysfs /sys
busybox mount -t devtmpfs devtmpfs /dev
busybox --install -s /bin
while IFS= read -r module; do
    insmod "$module"
done < /modules.list
mount -t virtiofs -o ro mcp /mcp
/bin/bash /demo.sh
umount /mcp
trap - EXIT
echo OXMCP_DEMO_PASSED
poweroff -f
