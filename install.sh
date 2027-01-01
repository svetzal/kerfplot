#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ -n "$(git status --porcelain)" ]; then
    echo "Commit or set aside local edits before installing." >&2
    exit 1
fi
scripts/check
cargo install --locked --path crates/cli
cargo install --locked --path crates/desktop
