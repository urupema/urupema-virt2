#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
    echo "usage: $0 <staging-root> <output.zip>" >&2
    exit 2
fi

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
stage=$(cd -- "$1" 2>/dev/null && pwd) || {
    echo "staging root does not exist: $1" >&2
    exit 1
}
prefix="$stage/opt/forja-node"
for file in \
    bin/qemu-system-x86_64 \
    bin/qemu-img \
    bin/vhost-user-nvrm \
    share/qemu/bios-256k.bin \
    share/forja-node/talos-metal-amd64.raw.zst \
    share/forja-node/talos-metal-amd64.raw.zst.sha256; do
    if [[ ! -x "$prefix/$file" && "$file" != share/* ]]; then
        echo "missing executable in staging root: opt/forja-node/$file" >&2
        exit 1
    fi
    if [[ ! -f "$prefix/$file" ]]; then
        echo "missing file in staging root: opt/forja-node/$file" >&2
        exit 1
    fi
done

(
    cd "$prefix/share/forja-node"
    sha256sum --check talos-metal-amd64.raw.zst.sha256
)

mkdir -p "$prefix/bin" "$stage/etc/systemd/system" "$stage/etc/forja-node"
install -m 0755 "$repo_root/packaging/forja-node/forja-node" "$prefix/bin/forja-node"
install -m 0755 "$repo_root/packaging/forja-node/forja-setup-host" "$prefix/bin/forja-setup-host"
install -m 0644 "$repo_root/packaging/forja-node/forja-leandro.service" "$stage/etc/systemd/system/forja-leandro.service"
install -m 0644 "$repo_root/packaging/forja-node/forja-node.service" "$stage/etc/systemd/system/forja-node.service"
install -m 0644 "$repo_root/packaging/forja-node/forja.env.example" "$stage/etc/forja-node/forja.env.example"
install -m 0755 "$repo_root/packaging/forja-node/install.sh" "$stage/install.sh"
install -m 0755 "$repo_root/packaging/forja-node/forja-install-deps" "$stage/forja-install-deps"
install -m 0755 "$repo_root/packaging/forja-node/forja-remove-previous" "$stage/forja-remove-previous"
install -m 0755 "$repo_root/packaging/forja-node/forja-check-services" "$stage/forja-check-services"
install -m 0644 "$repo_root/packaging/forja-node/README.md" "$stage/README.md"
install -m 0644 "$repo_root/packaging/forja-node/TALOS-NOTICE.txt" "$stage/TALOS-NOTICE.txt"
install -m 0644 "$repo_root/COPYING" "$stage/COPYING"

mkdir -p "$(dirname -- "$2")"
rm -f -- "$2"
(
    cd "$stage"
    zip -qr "$2" opt etc install.sh forja-install-deps forja-remove-previous \
        forja-check-services README.md TALOS-NOTICE.txt COPYING
)
