#[cfg(any(test, target_arch = "wasm32"))]
mod archive;
#[cfg(any(test, target_arch = "wasm32"))]
mod web;

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("meme-garden-web runs in the browser. Start it with scripts/web.sh.");
}
