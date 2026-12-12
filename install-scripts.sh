#!/bin/sh
set -eu

usage() {
    echo "Usage: sh install-scripts.sh [--prefix DIR] [--uninstall]"
    echo "Install bundled bin/ scripts into DIR/bin (default: \$HOME/.local/bin)"
    echo "and launcher-annotated scripts into DIR/share/noir-launcher/scripts."
    echo
    echo "Options:"
    echo "  --prefix DIR   install under DIR instead of \$HOME/.local"
    echo "  --uninstall    remove the installed helper scripts"
    echo "  -h, --help     print this help"
}

prefix=
uninstall=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --prefix)
            [ "$#" -ge 2 ] || { usage >&2; exit 2; }
            prefix=$2
            shift 2
            ;;
        --uninstall) uninstall=1; shift ;;
        *) echo "install-scripts: unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

if [ -z "$prefix" ]; then
    if [ -z "${HOME-}" ]; then
        echo "install-scripts: HOME is not set; pass --prefix" >&2
        exit 1
    fi
    prefix=$HOME/.local
fi
bin_dir=$prefix/bin
scripts_dir=${XDG_DATA_HOME:-$prefix/share}/noir-launcher/scripts

cd "$(dirname "$0")"

if [ "$uninstall" -eq 1 ]; then
    for file in bin/*; do
        [ -f "$file" ] || continue
        name=$(basename "$file")
        rm -f "$bin_dir/$name" "$scripts_dir/$name"
    done
    echo "install-scripts: removed bundled scripts from $bin_dir and $scripts_dir"
    exit 0
fi

for file in bin/*; do
    [ -f "$file" ] || continue
    name=$(basename "$file")
    install -Dm755 "$file" "$bin_dir/$name"
    if grep -q '^# @launcher\.title ' "$file"; then
        install -Dm755 "$file" "$scripts_dir/$name"
    fi
done
echo "install-scripts: installed bundled scripts into $bin_dir"
