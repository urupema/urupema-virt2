#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
package_script="$repo_root/packaging/forja-node/package.sh"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT

stage="$tmp/stage"
prefix="$stage/opt/forja-node"
mkdir -p "$prefix/bin" "$prefix/share/qemu" "$prefix/share/forja-node"
for binary in qemu-system-x86_64 qemu-img vhost-user-nvrm; do
    printf '#!/bin/sh\nexit 0\n' >"$prefix/bin/$binary"
    chmod 0755 "$prefix/bin/$binary"
done
printf 'test firmware\n' >"$prefix/share/qemu/bios-256k.bin"
printf 'test Talos image payload\n' >"$prefix/share/forja-node/talos-metal-amd64.raw.zst"
(cd "$prefix/share/forja-node" && sha256sum talos-metal-amd64.raw.zst > talos-metal-amd64.raw.zst.sha256)

archive="$tmp/forja-node.zip"
"$package_script" "$stage" "$archive"

unzip -Z1 "$archive" >"$tmp/archive-files"
for path in \
    opt/forja-node/bin/qemu-system-x86_64 \
    opt/forja-node/bin/qemu-img \
    opt/forja-node/bin/vhost-user-nvrm \
    opt/forja-node/share/qemu/bios-256k.bin \
    opt/forja-node/share/forja-node/talos-metal-amd64.raw.zst \
    opt/forja-node/share/forja-node/talos-metal-amd64.raw.zst.sha256 \
    opt/forja-node/bin/forja-node \
    opt/forja-node/bin/forja-setup-host \
    etc/systemd/system/forja-leandro.service \
    etc/systemd/system/forja-node.service \
    etc/forja-node/forja.env.example \
    install.sh \
    forja-install-deps \
    forja-remove-previous \
    forja-check-services \
    README.md \
    TALOS-NOTICE.txt \
    COPYING; do
    if ! grep -Fxq "$path" "$tmp/archive-files"; then
        printf 'missing from package: %s\n' "$path" >&2
        exit 1
    fi
done

printf 'tampered Talos image payload\n' >>"$prefix/share/forja-node/talos-metal-amd64.raw.zst"
if "$package_script" "$stage" "$tmp/tampered.zip" >/dev/null 2>&1; then
    echo 'package.sh unexpectedly accepted a Talos image with a bad checksum' >&2
    exit 1
fi

if "$package_script" "$stage/missing" "$tmp/invalid.zip" >/dev/null 2>&1; then
    echo 'package.sh unexpectedly accepted an incomplete QEMU install tree' >&2
    exit 1
fi

mockbin="$tmp/mockbin"
mkdir -p "$mockbin"
cat >"$mockbin/ip" <<'MOCK'
#!/usr/bin/env bash
printf 'default via 192.0.2.1 dev forja-br0 proto dhcp\n'
MOCK
cat >"$mockbin/nmcli" <<'MOCK'
#!/usr/bin/env bash
printf 'forja-br0-connection\n'
MOCK
chmod +x "$mockbin/ip" "$mockbin/nmcli"
PATH="$mockbin:$PATH" "$repo_root/packaging/forja-node/forja-setup-host" \
    >"$tmp/bridge-output"
if ! grep -Fq 'already the default-route interface' "$tmp/bridge-output"; then
    echo 'bridge setup did not accept an already-configured default bridge' >&2
    exit 1
fi

cat >"$mockbin/systemctl" <<'MOCK'
#!/usr/bin/env bash
if [[ $1 == is-active && $2 == --quiet ]]; then
    [[ $3 != "${FORJA_TEST_FAIL_SERVICE:-}" ]]
    exit
fi
printf 'journal %s\n' "$*" >>"$FORJA_TEST_LOG"
MOCK
chmod +x "$mockbin/systemctl"
cat >"$mockbin/journalctl" <<'MOCK'
#!/usr/bin/env bash
printf 'journal %s\n' "$*" >>"$FORJA_TEST_LOG"
MOCK
chmod +x "$mockbin/journalctl"
FORJA_TEST_LOG="$tmp/service.log" PATH="$mockbin:$PATH" \
    "$repo_root/packaging/forja-node/forja-check-services"
if FORJA_TEST_LOG="$tmp/service-failed.log" \
    FORJA_TEST_FAIL_SERVICE=forja-node.service PATH="$mockbin:$PATH" \
    "$repo_root/packaging/forja-node/forja-check-services" >/dev/null 2>&1; then
    echo 'service check unexpectedly accepted a failed QEMU service' >&2
    exit 1
fi
grep -Fq 'journal -u forja-node.service -n 40 --no-pager' "$tmp/service-failed.log"

grep -Fq 'UMask=0007' "$repo_root/packaging/forja-node/forja-leandro.service"
grep -Fq 'ExecStartPost=/usr/bin/chmod 0660 ${FORJA_NVRM_SOCKET}' \
    "$repo_root/packaging/forja-node/forja-leandro.service"
grep -Fq 'chmod 0660 "$FORJA_NVRM_SOCKET"' "$repo_root/packaging/forja-node/install.sh"
grep -Fq 'rm -rf /opt/forja-node' "$repo_root/packaging/forja-node/forja-remove-previous"
grep -Fq 'rm -f /etc/systemd/system/forja-node.service' \
    "$repo_root/packaging/forja-node/forja-remove-previous"

echo 'Forja package contents and missing-input checks passed.'
