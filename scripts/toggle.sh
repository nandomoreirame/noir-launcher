#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/toggle.sh [--emoji]"
    echo "Toggle the resident launcher, or start the installed or release build if it is absent."
    echo "With --emoji the window opens with the emoji picker query started."
}

emoji=0
case "${1-}" in
    -h|--help) usage; exit 0 ;;
    --emoji) emoji=1; shift ;;
esac
if [ "$#" -ne 0 ]; then
    usage >&2
    exit 2
fi

# The plain toggle keeps the fast D-Bus Activate path. The emoji toggle goes
# through the binary so HANDLES_COMMAND_LINE forwards --emoji to the resident
# instance (and starts it with the picker query when it is absent).
if [ "$emoji" -eq 0 ]; then
    if gdbus call --session --timeout 1 \
        --dest dev.nandomoreira.noir-launcher \
        --object-path /dev/nandomoreira/noir_launcher \
        --method org.freedesktop.Application.Activate '{}' >/dev/null 2>&1; then
        exit 0
    fi
fi

here=$(dirname "$0")
# Installed layout first, then the repository build, then PATH.
for candidate in "$here/noir-launcher" "$here/../target/release/noir-launcher"; do
    if [ -x "$candidate" ]; then
        if [ "$emoji" -eq 1 ]; then
            exec "$candidate" --emoji
        fi
        exec "$candidate"
    fi
done
if command -v noir-launcher >/dev/null 2>&1; then
    if [ "$emoji" -eq 1 ]; then
        exec noir-launcher --emoji
    fi
    exec noir-launcher
fi
echo "noir-launcher: not found; run scripts/install.sh or cargo build --release" >&2
exit 1
