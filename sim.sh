#!/usr/bin/env bash
# Launch the KeyOS simulator for nanoclaw-auth WITH a working window.
#
# Why this wrapper exists:
#   `foundation sim` must run inside the Foundation Nix dev shell (it provides the pinned nightly
#   Rust toolchain + the KeyOS target). But that dev shell ships build tools only — no graphics
#   libraries — so winit cannot open a window ("WaylandError(NoWaylandLib)"). Bolting on the host's
#   /usr/lib graphics libs breaks glibc. The fix: add wayland + libxkbcommon built from the SDK
#   flake's OWN locked nixpkgs revision (so the glibc matches the simulator binary exactly).
#
# Usage:  ./sim.sh        # builds (cached) + launches; window opens on your desktop
# Solved + verified: 2026-06-12.
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SDK="$HOME/.foundation/sdk/foundation-sdk-0.4.0-x86_64-unknown-linux-gnu"

# Kill any prior simulator instance first — a running sim holds app.elf (ETXTBSY) and the rebuild's
# "copy binary" step fails. Each Xous server is its own process, so match the whole simulator path.
pkill -9 -f "keyos/simulator" 2>/dev/null || true
sleep 1

REV="$(node -e 'const fs=require("fs");const l=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));console.log(l.nodes.nixpkgs.locked.rev)' "$SDK/flake.lock")"
echo "[sim.sh] glibc-matched graphics libs from nixpkgs ${REV:0:12}… (cached → fast)"
GFX="$(nix build --no-link --print-out-paths \
        "github:NixOS/nixpkgs/$REV#wayland" \
        "github:NixOS/nixpkgs/$REV#libxkbcommon" \
      | sed 's:$:/lib:' | paste -sd:)"

cd "$APP_DIR"
echo "[sim.sh] entering Foundation dev shell and launching simulator…"
exec nix develop "$SDK" --command bash -c \
  "export LD_LIBRARY_PATH=$GFX:\${LD_LIBRARY_PATH:-}; exec foundation sim"
