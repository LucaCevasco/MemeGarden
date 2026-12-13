#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
target=${CARGO_TARGET_DIR:-target}
wasm=wasm32-unknown-unknown
cargo build --locked -p meme-garden-core
cargo build --locked -p meme-garden-core --target "$wasm"
rustc --edition=2021 -L "dependency=$target/debug/deps" \
  --extern "meme_garden_core=$target/debug/libmeme_garden_core.rlib" \
  scripts/parity.rs -o "$scratch/native"
rustc --edition=2021 --target "$wasm" --crate-type=cdylib \
  -L "dependency=$target/$wasm/debug/deps" -L "dependency=$target/debug/deps" \
  --extern "meme_garden_core=$target/$wasm/debug/libmeme_garden_core.rlib" \
  scripts/parity.rs -o "$scratch/probe.wasm"
"$scratch/native" > "$scratch/expected"
node -e 'const bytes = require("fs").readFileSync(process.argv[1]);
  console.log(new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports.fingerprint().toString())' \
  "$scratch/probe.wasm" > "$scratch/actual"
diff -u "$scratch/expected" "$scratch/actual"
echo "Native and WASM event streams agree: $(cat "$scratch/actual")"
