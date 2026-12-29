//! Tests: the engine draws a scene to a PNG of the size of the window, refuses what it cannot draw before it builds anything, and forgets a
//! target.
//!
//! Pattern: Golden rows over the frame: the signature and the size of the picture, the refusal codes.

mod common;

use common::{checked, engine, node, scene, words};
use fs_core_engine::{DrawTarget, EngineDraw, FrameFormat, SceneCode};

#[test]
fn a_scene_is_drawn_to_a_png_of_the_size_of_the_window() {
    let blitz = engine();
    let drawn = scene(words(node(1, "text", (0, 0, 80, 24)), "text", "hello"));
    let frame = blitz.draw(DrawTarget(1), checked(&drawn)).expect("a frame");
    assert_eq!(frame.format, FrameFormat::Png);
    assert_eq!((frame.width, frame.height), (80, 24));
    assert_eq!(&frame.bytes[..8], b"\x89PNG\r\n\x1a\n");
    let decoder = png::Decoder::new(std::io::Cursor::new(&frame.bytes));
    let info = decoder.read_info().expect("a readable png");
    assert_eq!((info.info().width, info.info().height), (80, 24));
}

#[test]
fn a_block_the_engine_cannot_draw_is_refused_before_anything_is_built() {
    let blitz = engine();
    let drawn = scene(node(1, "gantt", (0, 0, 80, 24)));
    let refusal = blitz
        .draw(DrawTarget(1), checked(&drawn))
        .expect_err("a refusal");
    assert_eq!(refusal.code(), SceneCode::BlockUnsupported);
    assert!(blitz.frame(DrawTarget(1)).is_none());
}

#[test]
fn a_frame_is_kept_per_target_and_forgotten_with_it() {
    let blitz = engine();
    let drawn = scene(words(node(1, "text", (0, 0, 80, 24)), "text", "hello"));
    blitz.draw(DrawTarget(1), checked(&drawn)).expect("a frame");
    assert!(blitz.frame(DrawTarget(1)).is_some());
    assert!(blitz.frame(DrawTarget(2)).is_none());
    blitz.forget(DrawTarget(1));
    assert!(blitz.frame(DrawTarget(1)).is_none());
}

#[test]
fn the_size_a_scene_asks_for_beyond_the_capabilities_is_refused() {
    let blitz = engine();
    let drawn = scene(node(1, "text", (0, 0, 5000, 24)));
    let refusal = blitz
        .draw(DrawTarget(1), checked(&drawn))
        .expect_err("a refusal");
    assert_eq!(refusal.code(), SceneCode::SizeUnsupported);
}
