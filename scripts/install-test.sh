#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/install-test.sh"
    echo "Test scripts/install.sh and the installed toggle script in a temporary prefix."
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
    echo "install-test: run cargo build --release first" >&2
    exit 1
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

fail() {
    echo "install-test: FAIL ($1)" >&2
    exit 1
}

# Install into a prefix.
sh scripts/install.sh --prefix "$tmp/p" --skip-build >/dev/null || fail "install failed"
[ -x "$tmp/p/bin/noir-launcher" ] || fail "binary missing or not executable"
[ -x "$tmp/p/bin/noir-launcher-toggle" ] || fail "toggle script missing or not executable"

# A second run succeeds and changes nothing.
sum=$(cksum "$tmp/p/bin/noir-launcher" "$tmp/p/bin/noir-launcher-toggle")
sh scripts/install.sh --prefix "$tmp/p" --skip-build >/dev/null || fail "second install failed"
[ "$sum" = "$(cksum "$tmp/p/bin/noir-launcher" "$tmp/p/bin/noir-launcher-toggle")" ] || fail "second install changed files"

# Uninstall removes both files, and a second uninstall succeeds.
sh scripts/install.sh --prefix "$tmp/p" --uninstall >/dev/null || fail "uninstall failed"
[ ! -e "$tmp/p/bin/noir-launcher" ] || fail "binary still present"
[ ! -e "$tmp/p/bin/noir-launcher-toggle" ] || fail "toggle script still present"
sh scripts/install.sh --prefix "$tmp/p" --uninstall >/dev/null || fail "second uninstall failed"

# The default prefix is $HOME/.local.
mkdir "$tmp/home"
HOME="$tmp/home" sh scripts/install.sh --skip-build >/dev/null || fail "default prefix install failed"
[ -x "$tmp/home/.local/bin/noir-launcher" ] || fail "default prefix is not HOME/.local"

# Help and usage errors.
sh scripts/install.sh --help >/dev/null || fail "help exit code"
code=0
sh scripts/install.sh --bogus >/dev/null 2>&1 || code=$?
[ "$code" -eq 2 ] || fail "unknown flag exit code is $code, not 2"

# The installed toggle starts the binary that sits next to it when no daemon answers.
sh scripts/install.sh --prefix "$tmp/q" --skip-build >/dev/null
cat >"$tmp/q/bin/noir-launcher" <<STUB
#!/bin/sh
echo started >"$tmp/marker"
STUB
DBUS_SESSION_BUS_ADDRESS=unix:path="$tmp/none" "$tmp/q/bin/noir-launcher-toggle" || fail "toggle failed"
[ "$(cat "$tmp/marker" 2>/dev/null)" = started ] || fail "toggle did not start the sibling binary"

echo "install-test: PASS"
