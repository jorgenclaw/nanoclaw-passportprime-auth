#!/usr/bin/env bash
# Fast compile check for nanoclaw-auth — compiles the app (Slint + Rust) WITHOUT opening the
# simulator window. Use this after every screen to confirm it builds before moving on.
#
#   ./check.sh   ->  prints PASS or FAIL + the exact Slint/Rust errors
#
# Why this exists: `./sim.sh` opens a blocking GUI window (great for eyeballing a screen, useless
# for a quick "does it compile?"). The Slint compiler runs inside build.rs, so a plain `cargo build`
# surfaces every .slint error (unknown theme token, bad alignment, typo'd identifier) in seconds.
set -uo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SDK="$HOME/.foundation/sdk/foundation-sdk-0.4.0-x86_64-unknown-linux-gnu"
cd "$APP_DIR"

OUT="$(mktemp)"
nix develop "$SDK" --command bash -c 'cargo build 2>&1' > "$OUT" 2>&1
ec=$?

# Slint errors come from build.rs; Rust errors from the crate. Show both, hide benign noise.
ERRORS="$(grep -nE "Unknown unqualified|does not have a property|Unknown element|Syntax error|error\[|^error:|could not compile|\.slint:[0-9]" "$OUT" \
          | grep -ivE "rerun-if-changed|cargo:warning" | head -40)"

if [ $ec -eq 0 ] && [ -z "$ERRORS" ]; then
  echo "PASS — builds clean."
  grep -E "Finished" "$OUT" | tail -1
  rm -f "$OUT"; exit 0
fi

echo "FAIL — fix these before moving on:"
echo "------------------------------------------------------------"
echo "$ERRORS"
echo "------------------------------------------------------------"
echo "(full log: $OUT)"
exit 1
