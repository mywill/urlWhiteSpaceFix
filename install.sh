#!/usr/bin/env bash
set -euo pipefail

cargo build --release
mkdir -p ~/.local/bin
cp target/release/fixurl ~/.local/bin/fixUrl
echo "Installed fixUrl to ~/.local/bin/fixUrl"
