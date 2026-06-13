#!/usr/bin/env bash
# Capture the running simulator for the screenshot-driven UI loop (the 🟢 Qwen tier iterates by
# looking at these). Saves a timestamped PNG into ./screenshots/ and prints its path.
# Requires the simulator to already be running (./sim.sh in another shell).
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/screenshots"
mkdir -p "$DIR"
cosmic-screenshot --interactive=false --modal=false --notify=false --save-dir "$DIR" >/dev/null
shot="$(ls -t "$DIR"/*.png | head -1)"
echo "$shot"
