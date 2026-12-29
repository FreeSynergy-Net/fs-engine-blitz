//! `fs-engine-blitz`: the Blitz engine of the compositor. It implements `EngineDraw` of `fs-core-engine`: a checked scene becomes a document
//! of absolutely placed boxes (text, fills, rules) in the colours of the theme, Blitz (foreign, unchanged) lays it out and paints it with its
//! CPU renderer, and the frame answered is a PNG. No window, no GPU and no network: the same picture on every machine.
//!
//! Geometry is counted in pixels of the window. The trusted layer (frame with the program identity, the AI mark, the safe zone, the vault
//! and door prompt) is written LAST into the document, above the whole client tree, by builders no client block name can reach.
//!
//! A scene is only text, numbers and colours of the theme turned into a document by this crate: every text is cleaned and escaped, no
//! attribute holds client text, and the document loads nothing (no link, no image, no script, no font from the net).
//!
//! Pattern: Adapter (a Blitz document behind the engine draw port) with a Builder for the document (one function per block).
//!
//! Written with AI help (Claude Sonnet 5.5); AI participation is named openly in this repository.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boxes;
mod clean;
mod document;
mod engine;
mod fonts;
mod palette;
mod profile;
mod render;
mod table;
mod trusted;

pub use clean::{escape, text as clean_text};
pub use document::document;
pub use engine::{BLOCKS, BlitzEngine};
pub use palette::{Colour, Palette};
pub use profile::engine_profile;
