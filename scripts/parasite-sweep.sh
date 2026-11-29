#!/usr/bin/env bash
# Does contagiousness evolve against host fitness? Sweeps the contagion cost on
# the parasitic-memes preset, with and without horizontal channels.
# Usage: scripts/parasite-sweep.sh [seeds, default 100] [ticks, default 8000] > out.md
set -euo pipefail
seeds="${1:-100}"
ticks="${2:-8000}"
cargo build --release -q -p meme-garden-cli
for cost in 0.0 0.01 0.02 0.05 0.2; do
  ./target/release/meme-garden sweep --preset parasitic-memes --seeds "$seeds" --ticks "$ticks" \
    --ablation none,vertical-only --set "cognition.contagion_cost=$cost"
  echo
done
