#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/install.sh [--prefix DIR] [--skip-build] [--uninstall]"
    echo "Install noir-launcher and noir-launcher-toggle into DIR/bin (default: \$HOME/.local)."
    echo
    echo "Options:"
    echo "  --prefix DIR   install under DIR instead of \$HOME/.local"
    echo "  --skip-build   copy the existing release build without running cargo"
    echo "  --uninstall    remove both files"
    echo "  -h, --help     print this help"
}

prefix=
skip_build=0
uninstall=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --prefix)
            [ "$#" -ge 2 ] || { usage >&2; exit 2; }
            prefix=$2
            shift 2
            ;;
        --skip-build) skip_build=1; shift ;;
        --uninstall) uninstall=1; shift ;;
        *) echo "install: unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

if [ -z "$prefix" ]; then
    if [ -z "${HOME-}" ]; then
        echo "install: HOME is not set; pass --prefix" >&2
        exit 1
    fi
    prefix=$HOME/.local
fi
bin=$prefix/bin

if [ "$uninstall" -eq 1 ]; then
    rm -f "$bin/noir-launcher" "$bin/noir-launcher-toggle"
    echo "install: removed noir-launcher and noir-launcher-toggle from $bin"
    exit 0
fi

cd "$(dirname "$0")/.."
if [ "$skip_build" -eq 0 ]; then
    cargo build --release --locked
fi
if [ ! -x target/release/noir-launcher ]; then
    echo "install: target/release/noir-launcher is missing; run cargo build --release" >&2
    exit 1
fi

install -Dm755 target/release/noir-launcher "$bin/noir-launcher"
install -Dm755 scripts/toggle.sh "$bin/noir-launcher-toggle"
echo "install: installed noir-launcher and noir-launcher-toggle into $bin"
