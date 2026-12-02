#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

# install.sh puts the Linux toolchain here. Locally, rustup uses rust-toolchain.toml.
toolchain=/usr/local/lib/twelve-dollar-laravel-rust/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu
if [[ -x "$toolchain/bin/cargo" ]]; then
    export PATH="$toolchain/bin:$PATH"
fi

# Limit peak build memory on the 2 GB VM.
cargo build --locked --release --jobs 1
