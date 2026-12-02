#!/usr/bin/env bash
# Run once as root on Ubuntu 24.04 x86_64.
set -euo pipefail

apt-get update
apt-get install -y --no-install-recommends build-essential ca-certificates curl pkg-config

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
curl -fsSL https://static.rust-lang.org/rustup/archive/1.28.2/x86_64-unknown-linux-gnu/rustup-init -o "$work/rustup-init"
printf '%s  %s\n' 20a06e644b0d9bd2fbdbfd52d42540bdde820ea7df86e92e533c073da0cdd43c "$work/rustup-init" | sha256sum --check
chmod +x "$work/rustup-init"

prefix=/usr/local/lib/twelve-dollar-laravel-rust
RUSTUP_HOME="$prefix/rustup" CARGO_HOME="$prefix/cargo" \
    "$work/rustup-init" -y --no-modify-path --profile minimal --default-toolchain 1.99.1
chmod -R a+rX "$prefix"
