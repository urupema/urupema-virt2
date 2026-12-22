#!/usr/bin/env bash
set -euo pipefail

[[ $EUID -eq 0 ]] || { echo 'Run this installer as root.' >&2; exit 1; }
root=$(cd -- "$(dirname -- "$0")" && pwd)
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
systemctl daemon-reload
echo 'Installed files. Configure /etc/forja-node/forja.env and prepare the Talos disk before enabling services.'
