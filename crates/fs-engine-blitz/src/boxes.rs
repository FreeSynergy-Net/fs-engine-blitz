//! One absolutely placed box of the document: the geometry and the colours are numbers of the scene and the theme, the text is cleaned
//! and escaped, and no client text is ever put into an attribute.
//!
//! Pattern: Builder (one function writes one `div`); the only place that writes markup, so the escaping floor is in one file.

use std::fmt::Write as _;

use fs_core_engine::Geometry;

use crate::clean::escape;
use crate::palette::Colour;

/// The height of one line of text, in pixels.
pub const LINE: i32 = 18;

/// What a box looks like besides its place.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The colour of the text.
    pub ink: Colour,
    /// The colour behind the text, if the box fills its area.
    pub fill: Option<Colour>,
    /// Bold text.
    pub bold: bool,
    /// Struck-through text (a disabled thing: a cue is never a colour alone).
    pub struck: bool,
    /// Text aligned to the right edge.
    pub right: bool,
}

impl Look {
    /// Text in `ink`, no fill.
    #[must_use]
    pub const fn plain(ink: Colour) -> Self {
        Self {
            ink,
            fill: None,
            bold: false,
            struck: false,
            right: false,
        }
    }

    /// The same look with a fill.
    #[must_use]
    pub const fn on(self, fill: Colour) -> Self {
        Self {
            fill: Some(fill),
            ..self
        }
    }

    /// The same look in bold.
    #[must_use]
    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    /// The same look struck through.
    #[must_use]
    pub const fn struck(self) -> Self {
        Self {
            struck: true,
            ..self
        }
    }

    /// The same look aligned to the right.
    #[must_use]
    pub const fn right(self) -> Self {
        Self {
            right: true,
            ..self
        }
    }
}

/// Writes one box at `(x, y, width, height)` pixels with `text` (cleaned and escaped; an empty text is an empty box).
pub fn put(out: &mut String, x: i32, y: i32, width: u32, height: u32, text: &str, look: Look) {
    let mut style = format!(
        "left:{x}px;top:{y}px;width:{width}px;height:{height}px;color:{}",
        look.ink.css()
    );
    if let Some(fill) = look.fill {
        let _ = write!(style, ";background:{}", fill.css());
    }
    if look.bold {
        style.push_str(";font-weight:bold");
    }
    if look.right {
        style.push_str(";text-align:right");
    }
    let text = escape(text);
    if look.struck && !text.is_empty() {
        // the rule is a box of its own over the text, not the CSS decoration: the picture row reads it, and every renderer draws a box
        let _ = write!(
            out,
            "<div class=\"b\" style=\"{style}\"><span class=\"s\">{text}<i></i></span></div>"
        );
    } else {
        let _ = write!(out, "<div class=\"b\" style=\"{style}\">{text}</div>");
    }
}

/// Writes a box over the whole of `geometry`.
pub fn put_in(out: &mut String, geometry: Geometry, text: &str, look: Look) {
    put(
        out,
        geometry.x(),
        geometry.y(),
        geometry.width(),
        geometry.height(),
        text,
        look,
    );
}

/// Writes one line of text at row `row` of `geometry` (a line is [`LINE`] pixels high); a row below the box draws nothing.
pub fn line(out: &mut String, geometry: Geometry, row: i32, text: &str, look: Look) {
    let top = row.saturating_mul(LINE);
    let height = i32::try_from(geometry.height()).unwrap_or(i32::MAX);
    if top.saturating_add(LINE) > height {
        return;
    }
    put(
        out,
        geometry.x(),
        geometry.y().saturating_add(top),
        geometry.width(),
        u32::try_from(LINE).unwrap_or(0),
        text,
        look,
    );
}
