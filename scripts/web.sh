#!/usr/bin/env bash
# Serve the browser version at http://127.0.0.1:8765 and rebuild on change.
# Needs the wasm target and trunk (0.21 works on Rust 1.96):
#   rustup target add wasm32-unknown-unknown
#   cargo install trunk --version 0.21.14 --locked
set -euo pipefail
cd "$(dirname "$0")/../crates/meme-garden-web"
if [[ -n ${NO_COLOR:-} ]]; then export NO_COLOR=true; fi
exec trunk serve --release "$@"
