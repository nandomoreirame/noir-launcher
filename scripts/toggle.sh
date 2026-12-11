#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/toggle.sh"
    echo "Toggle the resident launcher or start a release build if it is absent."
}

case "${1-}" in
    -h|--help) usage; exit 0 ;;
esac
if [ "$#" -ne 0 ]; then
    usage >&2
    exit 2
fi

if gdbus call --session --timeout 1 \
    --dest dev.nandomoreira.noir-launcher \
    --object-path /dev/nandomoreira/noir_launcher \
    --method org.freedesktop.Application.Activate '{}' >/dev/null 2>&1; then
    exit 0
fi

launcher=$(dirname "$0")/../target/release/noir-launcher
if [ ! -x "$launcher" ]; then
    echo "noir-launcher: run cargo build --release first" >&2
    exit 1
fi
exec "$launcher"
