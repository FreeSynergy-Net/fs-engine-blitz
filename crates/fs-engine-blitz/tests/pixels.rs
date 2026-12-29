//! Tests: the rows that read the PICTURE, not the markup: glyphs are drawn (the shipped font works), the trusted layer covers a client box,
//! the AI mark shows in its colour, and a disabled line is struck through. The frame is decoded from the PNG the engine answers.
//!
//! Pattern: Pixel rows - one pixel of the picture is compared with the colour of the theme; a run of pixels stands for a line.

mod common;

use common::{checked, engine, node, scene, scene_with_trusted, words};
use fs_core_engine::{AiMark, DrawTarget, EngineDraw, NodeState, StateFlag};

/// A decoded picture: RGBA, row by row.
struct Picture {
    width: u32,
    rgba: Vec<u8>,
}

impl Picture {
    fn of(bytes: &[u8]) -> Self {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().expect("a readable png");
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).expect("a frame");
        assert_eq!(info.color_type, png::ColorType::Rgba, "RGBA expected");
        buffer.truncate(info.buffer_size());
        Self {
            width: info.width,
            rgba: buffer,
        }
    }

    fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let start = usize::try_from((y * self.width + x) * 4).expect("a place in the picture");
        [self.rgba[start], self.rgba[start + 1], self.rgba[start + 2]]
    }
}

fn hex(text: &str) -> [u8; 3] {
    let digits = text.trim_start_matches('#');
    let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).expect("a colour");
    [part(0), part(2), part(4)]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 24)
}

fn drawn(root: fs_core_engine::Node) -> Picture {
    let blitz = engine();
    let scene = scene(root);
    let frame = blitz.draw(DrawTarget(1), checked(&scene)).expect("a frame");
    Picture::of(&frame.bytes)
}

/// The most pixels of one row of the area that are near `colour`, over all rows of the area.
fn longest_run(picture: &Picture, area: (u32, u32, u32, u32), colour: [u8; 3]) -> u32 {
    let (x0, y0, width, height) = area;
    let mut best = 0;
    for y in y0..y0 + height {
        let mut run = 0;
        for x in x0..x0 + width {
            if near(picture.at(x, y), colour) {
                run += 1;
                best = best.max(run);
            } else {
                run = 0;
            }
        }
    }
    best
}

#[test]
fn a_text_draws_glyphs_in_the_ink_of_the_theme() {
    let picture = drawn(words(node(1, "text", (0, 0, 120, 18)), "text", "Hello"));
    let ink = hex("#1d2230");
    let inked = (0..18)
        .flat_map(|y| (0..120).map(move |x| (x, y)))
        .filter(|&(x, y)| near(picture.at(x, y), ink))
        .count();
    assert!(inked > 20, "the font drew {inked} pixels of ink");
    assert!(
        near(picture.at(119, 17), hex("#f7f8fb")),
        "the page colour stays where nothing is written"
    );
}

#[test]
fn the_trusted_frame_covers_a_client_box_below_it() {
    // a client item with the accent fill reaches under the frame (rows 0 to 17): the frame colour must show there
    let mut item = words(node(1, "item", (0, 0, 200, 54)), "label", "client");
    item.state = NodeState::default().with(StateFlag::Selected);
    let scene = scene_with_trusted(item, AiMark::Absent, None);
    let blitz = engine();
    let frame = blitz.draw(DrawTarget(1), checked(&scene)).expect("a frame");
    let picture = Picture::of(&frame.bytes);
    assert!(
        near(picture.at(190, 2), hex("#dfe3ee")),
        "the title bar covers the client fill: {:?}",
        picture.at(190, 2)
    );
    assert!(
        near(picture.at(190, 40), hex("#dbe6ff")),
        "the client fill shows below the frame and the safe zone"
    );
}

#[test]
fn the_ai_mark_shows_in_the_accent_at_the_right_edge_of_the_frame() {
    let root = words(node(1, "text", (0, 0, 200, 54)), "text", "x");
    let scene = scene_with_trusted(root, AiMark::Present, None);
    let blitz = engine();
    let frame = blitz.draw(DrawTarget(1), checked(&scene)).expect("a frame");
    let picture = Picture::of(&frame.bytes);
    assert!(
        near(picture.at(198, 1), hex("#dbe6ff")),
        "the mark fill: {:?}",
        picture.at(198, 1)
    );
    assert!(
        near(picture.at(100, 1), hex("#dfe3ee")),
        "the title bar left of the mark"
    );
}

#[test]
fn a_disabled_line_is_struck_through() {
    let mut disabled = words(node(1, "item", (0, 0, 160, 18)), "label", "Save the file");
    disabled.state = NodeState::default().with(StateFlag::Disabled);
    let picture = drawn(disabled);
    let run = longest_run(&picture, (0, 0, 160, 18), hex("#5d6475"));
    assert!(
        run >= 60,
        "a rule of the dim ink runs through the text, longest run {run}"
    );
}
