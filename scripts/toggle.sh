#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/toggle.sh [--emoji | --script NAME]"
    echo "Toggle the resident launcher, or start the installed or release build if it is absent."
    echo "With --emoji the window opens with the emoji picker query started."
    echo "With --script NAME the window opens in the prompt of that inline output script."
}

emoji=0
script=
script_given=0
case "${1-}" in
    -h|--help) usage; exit 0 ;;
    --emoji) emoji=1; shift ;;
    --script=*) script=${1#--script=}; script_given=1; shift ;;
    --script)
        [ "$#" -ge 2 ] || { usage >&2; exit 2; }
        script=$2
        script_given=1
        shift 2
        ;;
esac
if [ "$#" -ne 0 ]; then
    usage >&2
    exit 2
fi
if [ "$script_given" -eq 1 ] && [ -z "$script" ]; then
    usage >&2
    exit 2
fi

if [ "$emoji" -eq 0 ] && [ "$script_given" -eq 0 ]; then
    plain=1
else
    plain=0
fi

# The plain toggle keeps the fast D-Bus Activate path. The emoji and script
# toggles go through the binary so HANDLES_COMMAND_LINE forwards the flag to the
# resident instance (and starts it in that mode when it is absent).
if [ "$plain" -eq 1 ]; then
    if gdbus call --session --timeout 1 \
        --dest dev.nandomoreira.noir-launcher \
        --object-path /dev/nandomoreira/noir_launcher \
        --method org.freedesktop.Application.Activate '{}' >/dev/null 2>&1; then
        exit 0
    fi
fi

run() {
    if [ "$emoji" -eq 1 ]; then
        exec "$@" --emoji
    elif [ -n "$script" ]; then
        exec "$@" --script "$script"
    fi
    exec "$@"
}

here=$(dirname "$0")
# Installed layout first, then the repository build, then PATH.
for candidate in "$here/noir-launcher" "$here/../target/release/noir-launcher"; do
    if [ -x "$candidate" ]; then
        run "$candidate"
    fi
done
if command -v noir-launcher >/dev/null 2>&1; then
    run noir-launcher
fi
echo "noir-launcher: not found; run scripts/install.sh or cargo build --release" >&2
exit 1
