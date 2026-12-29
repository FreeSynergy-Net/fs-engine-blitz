//! The trusted layer in the document: the frame with the program identity, the AI mark, the safe zone and the vault or door prompt (a box
//! whose first row names its kind and its title). It is written LAST, above everything, and it fills its area first so that nothing a
//! client drew shows through. The text the person types is never drawn by the engine: the keys and the typed text go to the host (the
//! compositor routes them to the prompt while it is open), which answers; the engine only shows where the prompt is.
//!
//! Pattern: Adapter - the layer is plain data of the contract; every surface is placed at the geometry the compositor sent. These builders
//! are not in the table of client blocks, so no client block name can reach them. A cue is never a colour alone: the AI mark is the word `AI`.

use fs_core_engine::{AiMark, PromptKind, TrustedLayer};

use crate::boxes::{LINE, Look, line, put, put_in};
use crate::palette::Palette;

/// The word of the AI mark.
pub const AI_MARK: &str = "AI";
/// The word of a vault prompt (a cue is never a colour alone).
pub const VAULT_WORD: &str = "VAULT";
/// The word of a door prompt.
pub const DOOR_WORD: &str = "DOOR";

/// The pixels the AI mark takes at the right edge of the frame.
const AI_WIDTH: u32 = 28;

/// Writes the layer: the frame, the safe zone, then the prompt (above everything).
pub fn layer(out: &mut String, layer: &TrustedLayer, palette: &Palette) {
    if let Some(frame) = layer.frame() {
        let bar = Look::plain(palette.ink).on(palette.title).bold();
        put_in(out, frame.geometry, "", bar);
        line(out, frame.geometry, 0, frame.program.as_str(), bar);
        if layer.ai_mark() == Some(AiMark::Present) {
            // fail closed: the mark is always drawn; a frame narrower than the mark is covered by it whole, never left without it
            let marked = Look::plain(palette.accent_ink).on(palette.accent).bold();
            let width = frame.geometry.width();
            let mark_width = width.clamp(1, AI_WIDTH);
            let offset = width.saturating_sub(mark_width);
            let x = frame
                .geometry
                .x()
                .saturating_add(i32::try_from(offset).unwrap_or(0));
            put(
                out,
                x,
                frame.geometry.y(),
                mark_width,
                frame
                    .geometry
                    .height()
                    .clamp(1, u32::try_from(LINE).unwrap_or(18)),
                AI_MARK,
                marked,
            );
        }
    }
    if let Some(zone) = layer.safe_zone() {
        // the area the client may not cover: kept clear, painted in the page colour
        put_in(out, zone, "", Look::plain(palette.ink).on(palette.page));
    }
    if let Some(prompt) = layer.prompt() {
        put_in(
            out,
            prompt.geometry,
            "",
            Look::plain(palette.ink).on(palette.surface),
        );
        let word = match prompt.kind {
            PromptKind::Vault => VAULT_WORD,
            PromptKind::Door => DOOR_WORD,
        };
        let head = Look::plain(palette.accent_ink).on(palette.accent).bold();
        let title = format!("{word} {}", prompt.title.as_str());
        line(out, prompt.geometry, 0, &title, head);
    }
}
