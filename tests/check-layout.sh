#!/bin/sh
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT

if [ ! -f "$repo/src/qemu/meson.build" ]; then
    echo "Expected the QEMU Meson project in src/qemu" >&2
    exit 1
fi

test -L "$repo/src/qemu/linux-headers"
test "$(readlink -f "$repo/src/qemu/linux-headers")" = \
    "$(readlink -f "$repo/vendor/linux-headers")"
test -L "$repo/src/qemu/roms/seabios"
test "$(readlink -f "$repo/src/qemu/roms/seabios")" = \
    "$(readlink -f "$repo/external/qemu/roms/seabios")"
test "$(cd "$scratch" && "$repo/configure" --version)" = \
    "$(cat "$repo/src/qemu/VERSION")"
test "$(cd "$scratch" && "$repo/src/qemu/configure" --version)" = \
    "$(cat "$repo/src/qemu/VERSION")"
make -s -C "$repo" help >/dev/null
