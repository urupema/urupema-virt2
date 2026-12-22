# Forja Talos node package (experimental)

This ZIP contains a Linux x86_64 QEMU build and the Leandro NVIDIA vhost-user backend, plus an initial systemd and host setup. It starts one Talos VM with a sparse 200 GB qcow2 state disk and an optional mediated NVIDIA device.

## Current image limitation

The ZIP does **not** contain a generated Talos disk image or a Leandro guest-module extension. The currently checked Leandro guest modules target Linux 6.8 and 6.12; the current Talos kernel is newer. A module built for those kernels cannot be assumed to load in Talos. Build and validate `virtio_nvrm.ko` and `nvrm_nodes.ko` against the exact Talos kernel before supplying `FORJA_TALOS_IMAGE`. The intended experimental image must install the modules as a Talos system extension and use `module.sig_enforce=0`; that weakens kernel module trust and is only appropriate for trusted nodes. The service imports the raw Talos metal disk into its 200 GB qcow2 on first start, so use an installed Talos metal image, not an installer ISO.

NVIDIA guest userspace must be installed separately and match the host driver exactly. Its proprietary license means it is not included. The node must have a supported NVIDIA host driver and `/dev/nvidia*` device nodes. Leandro currently exposes one backend socket per VM; although the service can access all host NVIDIA device nodes, its backing-client code currently opens GPU 0. All-GPU allocation has not been validated.

The QEMU integration uses the generic `vhost-user-test-device-pci`, which QEMU documents as a development/prototyping device. Treat this bundle as a lab prototype, not a production node image.

## Install

Use a Linux x86_64 node with KVM, NetworkManager, `iproute2`, ZIP utilities, and the NVIDIA host driver. The workflow is built on Ubuntu 24.04; runtime shared libraries from that distribution are expected on the target.

```sh
unzip forja-node.zip -d forja-node
cd forja-node
sudo ./install.sh
sudo /opt/forja-node/bin/forja-setup-host
```

The bridge helper detects the default-route interface and supports DHCP connections managed by NetworkManager. It asks before changing host networking and stops without changes for static addressing or unsupported network managers. Verify the node remains reachable after bridge creation.

Copy the compatible Talos disk image to `/var/lib/forja-node/talos-base.raw`, then edit `/etc/forja-node/forja.env`. The QEMU service creates `/var/lib/forja-node/talos.qcow2` as a sparse disk with a 200 GB virtual capacity. It uses `FORJA_RAM` for both guest RAM and the shared-memory backend.

```sh
sudo systemctl enable --now forja-leandro.service forja-node.service
sudo journalctl -fu forja-node.service
```

The backend is configured for NVIDIA device 0 by its present implementation. Verify the actual Leandro NVIDIA path and GPU selection on each node before relying on it.
