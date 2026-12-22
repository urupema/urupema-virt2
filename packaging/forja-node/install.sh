#!/usr/bin/env bash
set -euo pipefail

[[ $EUID -eq 0 ]] || { echo 'Run this installer as root.' >&2; exit 1; }
root=$(cd -- "$(dirname -- "$0")" && pwd)
if ! command -v zstd >/dev/null; then
    if command -v apt-get >/dev/null; then
        apt-get update
        apt-get install -y zstd
    elif command -v dnf >/dev/null; then
        dnf install -y zstd
    elif command -v pacman >/dev/null; then
        pacman -Sy --noconfirm zstd
    else
        echo 'Install zstd with this host distribution package manager, then rerun.' >&2
        exit 1
    fi
fi
install -d -m 0755 /opt/forja-node /etc/forja-node /var/lib/forja-node
cp -a "$root/opt/forja-node/." /opt/forja-node/
install -m 0644 "$root/etc/systemd/system/forja-leandro.service" /etc/systemd/system/
install -m 0644 "$root/etc/systemd/system/forja-node.service" /etc/systemd/system/
install -m 0644 "$root/etc/forja-node/forja.env.example" /etc/forja-node/forja.env.example
if [[ ! -e /etc/forja-node/forja.env ]]; then
    install -m 0640 /etc/forja-node/forja.env.example /etc/forja-node/forja.env
fi
getent group forja >/dev/null || groupadd --system forja
id forja >/dev/null 2>&1 || useradd --system --home-dir /var/lib/forja-node --shell /usr/sbin/nologin --gid forja forja
usermod -aG kvm forja
chown -R forja:forja /var/lib/forja-node
talos_payload=/opt/forja-node/share/forja-node/talos-metal-amd64.raw.zst
talos_checksum=/opt/forja-node/share/forja-node/talos-metal-amd64.raw.zst.sha256
set -a
# shellcheck disable=SC1091
source /etc/forja-node/forja.env
set +a
talos_image=${FORJA_TALOS_IMAGE:-/var/lib/forja-node/talos-base.raw}
if [[ ! -s $talos_image ]]; then
    (cd "$(dirname -- "$talos_payload")" && sha256sum --check "$(basename -- "$talos_checksum")")
    install -d -m 0750 "$(dirname -- "$talos_image")"
    zstd --decompress --stdout "$talos_payload" > "$talos_image.tmp"
    mv "$talos_image.tmp" "$talos_image"
    chown forja:forja "$talos_image"
    chmod 0640 "$talos_image"
fi
[[ -c /dev/kvm ]] || { echo '/dev/kvm is required; enable virtualization and load KVM before install.' >&2; exit 1; }
[[ -e /dev/nvidiactl ]] || { echo 'Install a supported NVIDIA host driver and rerun install.sh.' >&2; exit 1; }
systemctl daemon-reload
/opt/forja-node/bin/forja-setup-host
systemctl enable forja-leandro.service forja-node.service
systemctl restart forja-leandro.service forja-node.service
echo 'QEMU and Talos are running. Talos boots in maintenance mode until a valid machine configuration is applied.'
