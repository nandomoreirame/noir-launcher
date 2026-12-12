#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/daemon-smoke.sh"
    echo "Check resident toggling with a release build in a Wayland session."
}

case "${1-}" in
    -h|--help) usage; exit 0 ;;
esac
if [ "$#" -ne 0 ]; then
    usage >&2
    exit 2
fi

cd "$(dirname "$0")/.."
if [ ! -x target/release/noir-launcher ]; then
    echo "daemon-smoke: run cargo build --release first" >&2
    exit 1
fi
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
    echo "daemon-smoke: a Wayland session is required" >&2
    exit 1
fi

# Give the test its own application ID registration.
export GTK_A11Y=none
exec dbus-run-session --config-file=scripts/test-session.conf -- sh -eu <<'SMOKE'
log=$(mktemp)
daemon=
cleanup() {
    if [ -n "$daemon" ]; then
        kill "$daemon" 2>/dev/null || :
        wait "$daemon" 2>/dev/null || :
    fi
    rm -f "$log"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

fail() {
    cat "$log" >&2
    echo "daemon-smoke: FAIL ($1)" >&2
    exit 1
}

wait_for_events() {
    attempts=0
    while [ "$attempts" -lt 100 ]; do
        kill -0 "$daemon" 2>/dev/null || fail "daemon exited"
        if [ "$(grep -E '^(shown|hidden)$' "$log" || :)" = "$1" ]; then
            return
        fi
        attempts=$((attempts + 1))
        sleep 0.05
    done
    fail "timed out waiting for visibility changes"
}

unset NOIR_LAUNCHER_BENCH
export GDK_BACKEND=wayland
NOIR_LAUNCHER_LOG=1 sh scripts/toggle.sh 2>"$log" &
daemon=$!
wait_for_events 'shown'
timeout 5 ./target/release/noir-launcher || fail "second invocation did not exit"
wait_for_events 'shown
hidden'
timeout 5 ./target/release/noir-launcher || fail "third invocation did not exit"
wait_for_events 'shown
hidden
shown'
timeout 5 ./target/release/noir-launcher || fail "fourth invocation did not exit"
wait_for_events 'shown
hidden
shown
hidden'
kill -0 "$daemon" 2>/dev/null || fail "daemon did not survive hiding"
timeout 5 sh scripts/toggle.sh || fail "D-Bus shortcut did not exit"
wait_for_events 'shown
hidden
shown
hidden
shown'

# Hide the daemon window first: opening dmenu steals focus, and a visible
# daemon window would hide itself on focus loss by design.
timeout 5 sh scripts/toggle.sh || fail "hide before dmenu did not exit"
wait_for_events 'shown
hidden
shown
hidden
shown
hidden'

# Standalone dmenu: prints the first row without touching the daemon window.
before="$(grep -E '^(shown|hidden)$' "$log" || :)"
dmenu_pick="$(printf 'alpha\nbeta\n' | NOIR_LAUNCHER_DMENU_AUTOPICK=1 timeout 5 ./target/release/noir-launcher --dmenu)" || fail "dmenu autopick did not exit 0"
[ "$dmenu_pick" = "alpha" ] || fail "dmenu autopick printed '$dmenu_pick' instead of alpha"
kill -0 "$daemon" 2>/dev/null || fail "daemon died during dmenu"
[ "$(grep -E '^(shown|hidden)$' "$log" || :)" = "$before" ] || fail "dmenu toggled the daemon window"

# Background start: the resident process stays hidden until a toggle.
kill "$daemon" 2>/dev/null || :
wait "$daemon" 2>/dev/null || :
daemon=
: >"$log"
NOIR_LAUNCHER_LOG=1 ./target/release/noir-launcher --background 2>"$log" &
daemon=$!
sleep 1
kill -0 "$daemon" 2>/dev/null || fail "background daemon exited"
[ -z "$(grep -E '^(shown|hidden)$' "$log" || :)" ] || fail "background start showed the window"
timeout 5 ./target/release/noir-launcher --background || fail "second background run did not exit"
sleep 0.3
[ -z "$(grep -E '^(shown|hidden)$' "$log" || :)" ] || fail "second background run toggled the window"
timeout 5 sh scripts/toggle.sh || fail "toggle after a background start failed"
wait_for_events 'shown'
echo "daemon-smoke: PASS"
SMOKE
