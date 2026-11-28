#!/usr/bin/env bash
# Rerunnable evidence for every outcome claim in the README: each preset under
# the standard ablation matrix. Usage: scripts/sweep-matrix.sh [seeds] > out.md
set -euo pipefail
seeds="${1:-100}"
cargo build --release -q -p meme-garden-cli
for level in low mid high; do
  ./target/release/meme-garden sweep --preset "cooperation-vs-selfish-$level" --seeds "$seeds"
  echo
done
