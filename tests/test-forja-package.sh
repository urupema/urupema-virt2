#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
package_script="$repo_root/packaging/forja-node/package.sh"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT

stage="$tmp/stage"
prefix="$stage/opt/forja-node"
mkdir -p "$prefix/bin" "$prefix/share/qemu"
for binary in qemu-system-x86_64 qemu-img vhost-user-nvrm; do
    printf '#!/bin/sh\nexit 0\n' >"$prefix/bin/$binary"
    chmod 0755 "$prefix/bin/$binary"
done
printf 'test firmware\n' >"$prefix/share/qemu/bios-256k.bin"

archive="$tmp/forja-node.zip"
"$package_script" "$stage" "$archive"

unzip -Z1 "$archive" >"$tmp/archive-files"
for path in \
    opt/forja-node/bin/qemu-system-x86_64 \
    opt/forja-node/bin/qemu-img \
    opt/forja-node/bin/vhost-user-nvrm \
    opt/forja-node/share/qemu/bios-256k.bin \
    opt/forja-node/bin/forja-node \
    opt/forja-node/bin/forja-setup-host \
    etc/systemd/system/forja-leandro.service \
    etc/systemd/system/forja-node.service \
    etc/forja-node/forja.env.example \
    install.sh \
    README.md \
    COPYING; do
    if ! grep -Fxq "$path" "$tmp/archive-files"; then
        printf 'missing from package: %s\n' "$path" >&2
        exit 1
    fi
done

if "$package_script" "$stage/missing" "$tmp/invalid.zip" >/dev/null 2>&1; then
    echo 'package.sh unexpectedly accepted an incomplete QEMU install tree' >&2
    exit 1
fi

echo 'Forja package contents and missing-input checks passed.'
