#!/usr/bin/env bash
set -euo pipefail

workspace=${GITHUB_WORKSPACE:-$PWD}
stage=${FORJA_STAGE:?FORJA_STAGE must name the package staging directory}

export DEBIAN_FRONTEND=noninteractive
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
    build-essential ca-certificates clang curl git libclang-dev pkg-config \
    python3 python3-venv ninja-build zlib1g-dev libglib2.0-dev libfdt-dev \
    libpixman-1-dev libcap-ng-dev libattr1-dev libnuma-dev libgcrypt20-dev \
    libgnutls28-dev libseccomp-dev libzstd-dev

export PYTHON="$(command -v python3)"
export CARGO_HOME=/tmp/forja-cargo-home
export RUSTUP_HOME=/tmp/forja-rustup-home
curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | \
    sh -s -- -y --profile minimal --default-toolchain stable
export PATH="$CARGO_HOME/bin:$PATH"

cd "$workspace"
make configure BUILD_DIR=build/forja-node \
    QEMU_CONFIGURE_ARGS='--target-list=x86_64-softmmu --enable-kvm --disable-linux-aio --disable-docs --disable-werror --prefix=/opt/forja-node'
make build BUILD_DIR=build/forja-node
install -d -m 0755 "$stage"
DESTDIR="$stage" ninja -C build/forja-node install

cd "$workspace/src/qemu/contrib/leandro"
cargo build --locked --release --all-features -p vhost-user-nvrm
install -m 0755 target/release/vhost-user-nvrm \
    "$stage/opt/forja-node/bin/vhost-user-nvrm"
