//! Blitz in one function: the document text in, the bytes of a PNG out.
//!
//! Pattern: Adapter - Blitz (foreign, unchanged) parses the document, resolves style and layout, and paints on a canvas of `anyrender`;
//! the CPU renderer gives an RGBA buffer, the `png` crate writes it. The document is built by this crate from numbers and cleaned text; no
//! network provider is given, so nothing is loaded. A failure of any step is an engine failure, never a scene refusal.

use anyrender::render_to_buffer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::DocumentConfig;
use blitz_html::HtmlDocument;
use blitz_paint::paint_scene;
use blitz_traits::shell::{ColorScheme, Viewport};
use fs_core_engine::EngineFailure;

/// The PNG of the document `html` at `width` x `height` pixels.
///
/// # Errors
/// [`EngineFailure::Other`] when the picture cannot be made or written.
pub fn png(html: &str, width: u32, height: u32) -> Result<Vec<u8>, EngineFailure> {
    if width == 0 || height == 0 {
        return Err(EngineFailure::Other);
    }
    let mut document = HtmlDocument::from_html(
        html,
        DocumentConfig {
            font_ctx: Some(crate::fonts::context()),
            ..DocumentConfig::default()
        },
    );
    document
        .as_mut()
        .set_viewport(Viewport::new(width, height, 1.0, ColorScheme::Light));
    document.as_mut().resolve(0.0);
    let buffer = render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| paint_scene(scene, document.as_ref(), 1.0, width, height),
        width,
        height,
    );
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|_| EngineFailure::Other)?;
    writer
        .write_image_data(&buffer)
        .map_err(|_| EngineFailure::Other)?;
    writer.finish().map_err(|_| EngineFailure::Other)?;
    Ok(bytes)
}
