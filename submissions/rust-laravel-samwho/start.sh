#!/usr/bin/env bash
set -euo pipefail
# Keep relative database paths relative to the caller, but boot Laravel in the
# app directory so it cannot serve files from the caller's public/ directory.
[[ ${SQLITE_PATH:?} = /* ]] || export SQLITE_PATH="$PWD/$SQLITE_PATH"
cd "$(dirname "$0")"
exec ./target/release/twelve-dollar-laravel-rust serve --host "${HOST:?}" --port "${PORT:?}"
