//! The output floor: no character that hides, reorders or smuggles text reaches the document, and no text can open a tag.
//!
//! Pattern: Sanitiser at the boundary (one pass before the output, never a filter per builder). The unsafe characters are the list of the
//! contract (`is_unsafe_character`: controls, format characters, the line and paragraph separators); each is mapped to U+FFFD, a visible
//! mark, never silence. The text is then escaped for HTML text and attribute use.

use fs_core_engine::is_unsafe_character;

/// The replacement of a character that may not reach the document.
const MARK: char = '\u{FFFD}';

/// The text with each unsafe character mapped to U+FFFD.
#[must_use]
pub fn text(text: &str) -> String {
    text.chars()
        .map(|c| if is_unsafe_character(c) { MARK } else { c })
        .collect()
}

/// The text cleaned and escaped for the body of an element: `&`, `<`, `>`, `"` and `'` become entities.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in self::text(text).chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}
