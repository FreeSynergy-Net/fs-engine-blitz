//! The font of the engine: shipped as data, never searched on the machine and never fetched. The same glyphs on every machine, so a
//! picture is the same picture.
//!
//! Pattern: Adapter - a `FontContext` of Blitz's text layer (foreign, unchanged) with the two faces of one family registered from the bytes
//! of the files in `data/fonts/` and NO system fonts. The licence of the font (Bitstream Vera and `DejaVu`, free to ship) is in the same folder.

use std::sync::Arc;

use parley::FontContext;
use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache};

/// The family the document names.
pub const FAMILY: &str = "DejaVu Sans";

const REGULAR: &[u8] = include_bytes!("../data/fonts/DejaVuSans.ttf");
const BOLD: &[u8] = include_bytes!("../data/fonts/DejaVuSans-Bold.ttf");

/// A font context that knows the shipped font only.
#[must_use]
pub fn context() -> FontContext {
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    for bytes in [REGULAR, BOLD] {
        collection.register_fonts(Blob::new(Arc::new(bytes)), None);
    }
    FontContext {
        collection,
        source_cache: SourceCache::default(),
    }
}
