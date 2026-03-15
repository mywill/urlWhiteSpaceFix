#!/bin/bash
set -euo pipefail

apt-get update
apt-get install -y build-essential pkg-config xclip xsel wl-clipboard
