=====================
Urupema Virtualization
=====================

This repository contains the QEMU emulator and the integrated Leandro
vhost-user-NVRM backend. The QEMU source and its upstream build system live
under ``src/qemu``. The repository root provides a configure wrapper and a
Makefile for out-of-tree builds.

Supported guest architectures
==============================

The retained QEMU guest CPU families are ``i386`` (x86), ``x86_64``,
``arm``, ``aarch64`` (arm64) and ``riscv64``. Other CPU target
implementations, architecture-specific machine support, target configurations
and per-target TCG tests have been removed. Host-side TCG backends remain so
these guests can still be built on supported host platforms.

Repository layout
=================

* ``src/qemu/`` contains QEMU, its Meson project, tests, internal libraries,
  tools and documentation. Leandro remains a single workspace in
  ``src/qemu/contrib/leandro``.
* ``vendor/linux-headers/`` contains QEMU's exported Linux UAPI headers.
  ``src/qemu/linux-headers`` links to this directory so the existing QEMU
  configure, Meson and update scripts keep their expected path.
* ``external/qemu/roms/`` contains the QEMU firmware source submodules.
  Symlinks under ``src/qemu/roms`` preserve the paths expected by QEMU.
* QEMU's internal libraries stay with their Meson owners in ``src/qemu``; the
  Leandro crates stay in their single Cargo workspace. There is no separate
  top-level ``lib/`` layer that would split either build graph.
* ``project.aicp`` records repository modules and build entry points.

Build
=====

Configure and build with the root wrappers:

.. code-block:: console

   ./configure --target-list=x86_64-softmmu --disable-werror
   make build

The default build directory is ``build/qemu``. Use ``make configure`` to
configure from Make, and pass QEMU options with ``QEMU_CONFIGURE_ARGS``:

.. code-block:: console

   make configure QEMU_CONFIGURE_ARGS="--target-list=arm-softmmu,aarch64-softmmu --disable-werror"
   make build

The original QEMU configure script remains available at
``src/qemu/configure``. Build from another directory by invoking this
repository's root ``configure`` there. Use ``make check`` to run the configured
QEMU tests and ``make install`` for the configured install prefix.

Leandro
========

The Leandro source is included directly under ``src/qemu/contrib/leandro``.
Its Rust backend can be built with ``ninja -C build/qemu leandro-build`` after
configuring QEMU with vhost-user support. ``ninja -C build/qemu leandro-check``
runs Leandro's checks.

At runtime, start ``vhost-user-nvrm --nvrm /run/leandro/nvrm.sock`` and attach
the generic QEMU vhost-user PCI device with VirtIO ID 60, two queues of 256
entries, and the same socket:

.. code-block:: shell

  -chardev socket,id=nvrm,path=/run/leandro/nvrm.sock \
  -device vhost-user-test-device-pci,chardev=nvrm,virtio-id=60,num_vqs=2,vq_size=256

The NVIDIA ABI module ``src/qemu/contrib/leandro/crates/nvrm-abi/src/nvgpu.rs``
was rewritten from NVIDIA's published driver headers. It no longer contains
the previous gVisor-derived implementation. The Cloud Hypervisor patch series
was removed because QEMU already implements the required vhost-user shared
memory protocol. The optional ``vhost-device-input`` package selects its
BSD-3-Clause license option. Component copyright, SPDX and license notices are
retained; see ``src/qemu/contrib/leandro/LICENSES.md``.

Forja node package
==================

The ``Build Forja node package`` GitHub Actions workflow builds a Linux x86_64
QEMU and Leandro ZIP with systemd units and a NetworkManager bridge setup
helper. It builds a Talos v1.14.8 metal disk with experimental unsigned module
loading enabled, and the installer verifies and unpacks it automatically. The
Talos image remains under its upstream MPL-2.0 terms. The bundle still lacks a
Leandro extension for the Talos kernel and cluster machine configuration, and
Leandro's backing-client code currently opens GPU 0. See
``packaging/forja-node/README.md`` for prerequisites and these limits.

Licensing
=========

The combined QEMU and Leandro distribution is licensed under GPL-2.0-only.
Existing per-file copyright, SPDX and third-party notices remain applicable.
Permissively licensed components are included under GPL-2.0-only where their
terms allow it. The license text is in ``COPYING``; component license details
are documented in ``LICENSE`` and the corresponding component notice files.
