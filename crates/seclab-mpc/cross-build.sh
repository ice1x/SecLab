#!/usr/bin/env bash
# Cross-compiles the MPC plugin library for both MPC CPU families with cargo-zigbuild, against
# glibc 2.31 (the MPC Plugin SDK's target; MPC OS ships 2.31-2.39), using the SDK's CPU tuning:
#   arm32 — armv7-unknown-linux-gnueabihf, Cortex-A17 (MPC One / One+ / Live / X / Key 61 …)
#   arm64 — aarch64-unknown-linux-gnu,     Cortex-A55 (MPC Live III / XL / Sample …)
# Needs: rustup targets armv7-unknown-linux-gnueabihf + aarch64-unknown-linux-gnu, `zig`
# (e.g. `pip install ziglang`) and `cargo install cargo-zigbuild`.
#
# Usage: cross-build.sh <output dir>   → <dir>/seclab-mpc-arm32.so, <dir>/seclab-mpc-arm64.so
set -euo pipefail

out=$1
mkdir -p "$out"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUSTFLAGS="-C target-cpu=cortex-a17"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C target-cpu=cortex-a55"
# Symbol tables are dead weight on the device; the dynamic export (VSTPluginMain) stays.
export CARGO_PROFILE_RELEASE_STRIP=symbols

build() { # <rust target> <suffix>
    cargo zigbuild --release -p seclab-mpc --target "$1.2.31"
    cp "target/$1/release/libseclab_mpc.so" "$out/seclab-mpc-$2.so"
    echo "built $out/seclab-mpc-$2.so"
}
build armv7-unknown-linux-gnueabihf arm32
build aarch64-unknown-linux-gnu arm64
