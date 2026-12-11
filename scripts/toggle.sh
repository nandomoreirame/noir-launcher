#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/toggle.sh"
    echo "Toggle the resident launcher, or start the installed or release build if it is absent."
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

here=$(dirname "$0")
# Installed layout first, then the repository build, then PATH.
for candidate in "$here/noir-launcher" "$here/../target/release/noir-launcher"; do
    if [ -x "$candidate" ]; then
        exec "$candidate"
    fi
done
if command -v noir-launcher >/dev/null 2>&1; then
    exec noir-launcher
fi
echo "noir-launcher: not found; run scripts/install.sh or cargo build --release" >&2
exit 1
