//! Tests: the document of a scene says every cue with a mark, never puts client text where it can open a tag, and writes the trusted layer
//! after the client tree.
//!
//! Pattern: Golden rows - the text of the document is compared with what a person reads.

mod common;

use common::{html, node, scene_with_trusted, words};
use fs_core_engine::{AiMark, NodeState, StateFlag};
use fs_engine_blitz::{BLOCKS, document};

#[test]
fn a_text_is_written_at_its_place() {
    let page = html(words(node(1, "text", (4, 6, 90, 18)), "text", "hello"));
    assert!(
        page.contains("left:4px;top:6px;width:90px;height:18px"),
        "{page}"
    );
    assert!(page.contains(">hello</div>"));
}

#[test]
fn client_text_cannot_open_a_tag_or_an_attribute() {
    let hostile = "<script>alert(1)</script><img src=x onerror=1>\" onload=\"x";
    let page = html(words(node(1, "text", (0, 0, 200, 18)), "text", hostile));
    assert!(!page.contains("<script"), "{page}");
    assert!(!page.contains("<img"), "{page}");
    assert!(page.contains("&lt;script&gt;"), "{page}");
    assert!(page.contains("&quot; onload=&quot;x"), "{page}");
}

#[test]
fn control_and_direction_characters_become_the_visible_mark() {
    let page = html(words(
        node(1, "text", (0, 0, 200, 18)),
        "text",
        "a\u{1b}[31mb\u{202e}c\u{2028}d",
    ));
    assert!(!page.contains('\u{1b}'));
    assert!(!page.contains('\u{202e}'));
    assert!(!page.contains('\u{2028}'));
    assert!(page.contains("a\u{fffd}[31mb\u{fffd}c\u{fffd}d"), "{page}");
}

#[test]
fn a_selected_line_has_the_mark_and_a_disabled_one_is_struck_through() {
    let mut selected = words(node(1, "item", (0, 0, 120, 18)), "label", "Open");
    selected.state = NodeState::default().with(StateFlag::Selected);
    assert!(html(selected).contains("&gt; Open"));
    let mut disabled = words(node(2, "item", (0, 0, 120, 18)), "label", "Save");
    disabled.state = NodeState::default().with(StateFlag::Disabled);
    assert!(html(disabled).contains("text-decoration:line-through"));
}

#[test]
fn the_trusted_layer_is_written_after_the_client_tree() {
    let root = words(node(1, "text", (0, 0, 120, 54)), "text", "client words");
    let drawn = scene_with_trusted(root, AiMark::Present, None);
    let geometry = drawn.root.geometry;
    let page = document(
        &drawn,
        geometry.width(),
        geometry.height(),
        &common::palette(),
    );
    let client = page.find("client words").expect("the client text");
    let frame = page.find(">Tasks</div>").expect("the program name");
    let mark = page.find(">AI</div>").expect("the AI mark");
    assert!(client < frame && frame < mark, "{page}");
}

#[test]
fn the_table_of_blocks_names_what_is_drawn() {
    assert_eq!(BLOCKS.len(), 11);
    assert!(BLOCKS.contains(&"table") && BLOCKS.contains(&"status-line"));
}
