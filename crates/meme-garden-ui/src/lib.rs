//! The Meme Garden screen without a terminal: app state, input handling, and
//! ratatui drawing. `meme-garden-cli` drives it with crossterm and
//! `meme-garden-web` with ratzilla, so both show the same interface.

mod app;
mod view;

pub use app::{describe_action, Activity, App, Controls, FeedLine, Key, Panel};
pub use view::{draw, render_text, world_cell_at};
