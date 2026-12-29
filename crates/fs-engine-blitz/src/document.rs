//! The document of a scene: one `div` per drawn thing, in the order of the tree (a node, then its children), the trusted layer LAST so that
//! it covers the client tree.
//!
//! Pattern: Visitor over the node tree (one function per block). Positions are window-relative pixels. A cue never rests on colour alone: a
//! selected line has the mark `>`, a disabled one is struck through, a problem has the mark `!`.

use fs_core_engine::{Node, Scene, StateFlag};

use crate::boxes::{LINE, Look, line, put, put_in};
use crate::fonts::FAMILY;
use crate::palette::Palette;

/// The mark of a selected line.
pub const SELECTED_MARK: &str = ">";
/// The mark of a problem.
pub const PROBLEM_MARK: &str = "!";

/// The whole document of `scene` at `width` x `height` pixels.
#[must_use]
pub fn document(scene: &Scene, width: u32, height: u32, palette: &Palette) -> String {
    let mut body = String::new();
    node(&mut body, &scene.root, palette);
    crate::trusted::layer(&mut body, &scene.trusted, palette);
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>\
         html,body{{margin:0;padding:0}}\
         body{{position:relative;width:{width}px;height:{height}px;overflow:hidden;background:{page};color:{ink};\
         font-family:'{FAMILY}';font-size:14px;line-height:{LINE}px}}\
         .b{{position:absolute;box-sizing:border-box;overflow:hidden;white-space:nowrap}}\
         .s{{display:inline-block;position:relative}}\
         .s i{{position:absolute;left:0;right:0;top:9px;height:1px;background:currentColor}}\
         </style></head><body>{body}</body></html>",
        page = palette.page.css(),
        ink = palette.ink.css(),
    )
}

fn node(out: &mut String, node_ref: &Node, palette: &Palette) {
    let geometry = node_ref.geometry;
    let ink = Look::plain(palette.ink);
    let dim = Look::plain(palette.ink_dim);
    match node_ref.block.as_str() {
        "text" => line(
            out,
            geometry,
            0,
            node_ref.text_slot("text").unwrap_or(""),
            ink,
        ),
        "empty-state" => {
            line(
                out,
                geometry,
                0,
                node_ref.text_slot("title").unwrap_or(""),
                ink.bold(),
            );
            line(
                out,
                geometry,
                1,
                node_ref.text_slot("text").unwrap_or(""),
                dim,
            );
            for (at, action) in node_ref.list_slot("activate").iter().enumerate() {
                let label = format!("[{}]", action.text_slot("label").unwrap_or(""));
                let row = i32::try_from(at).unwrap_or(0).saturating_add(3);
                line(out, geometry, row, &label, ink);
            }
        }
        "item" => item(out, node_ref, palette),
        "detail-page" => detail_page(out, node_ref, palette),
        "partial-notice" => {
            let look = Look::plain(palette.problem_ink).on(palette.problem);
            put_in(out, geometry, "", look);
            let text = format!(
                "{PROBLEM_MARK} {}",
                node_ref.text_slot("text").unwrap_or("")
            );
            line(out, geometry, 0, &text, look);
        }
        "status-line" => {
            let problem = node_ref.flag_slot("problem");
            let look = if problem {
                Look::plain(palette.problem_ink).on(palette.problem)
            } else {
                Look::plain(palette.ink).on(palette.bar)
            };
            put_in(out, geometry, "", look);
            let mark = if problem { PROBLEM_MARK } else { "i" };
            let text = format!("{mark} {}", node_ref.text_slot("text").unwrap_or(""));
            line(out, geometry, 0, &text, look);
        }
        "split" => dividers(out, node_ref, palette),
        "workbench" => workbench(out, node_ref, palette),
        "table" => crate::table::paint(out, node_ref, palette),
        _ => {}
    }
    for child in &node_ref.children {
        node(out, child, palette);
    }
}

fn item(out: &mut String, item: &Node, palette: &Palette) {
    let selected = item.state.has(StateFlag::Selected);
    let disabled = item.state.has(StateFlag::Disabled);
    let mut look = Look::plain(palette.ink);
    if selected {
        look = Look::plain(palette.accent_ink).on(palette.accent);
        put_in(out, item.geometry, "", look);
    }
    if disabled {
        look = Look::plain(palette.ink_dim).struck();
        if selected {
            look = look.on(palette.accent);
        }
    }
    let mark = if selected { SELECTED_MARK } else { " " };
    let label = format!("{mark} {}", item.text_slot("label").unwrap_or(""));
    line(out, item.geometry, 0, &label, look);
    if let Some(shortcut) = item.text_slot("shortcut") {
        line(out, item.geometry, 0, shortcut, look.right());
    }
}

fn detail_page(out: &mut String, page: &Node, palette: &Palette) {
    let ink = Look::plain(palette.ink);
    let dim = Look::plain(palette.ink_dim);
    let mut row = 0_i32;
    let mut put_row = |out: &mut String, text: &str, look: Look| {
        line(out, page.geometry, row, text, look);
        row = row.saturating_add(1);
    };
    if let Some(name) = page.picture_slot("face") {
        // this engine shows no picture yet: the name is said, never an image made up
        put_row(out, &format!("[picture: {name}]"), dim);
    }
    put_row(out, page.text_slot("title").unwrap_or(""), ink.bold());
    if let Some(summary) = page.text_slot("summary") {
        put_row(out, summary, dim);
    }
    if let Some(state) = page.text_slot("state") {
        put_row(out, state, dim);
    }
    for field in page.list_slot("fields") {
        let text = format!(
            "{}: {}",
            field.text_slot("label").unwrap_or(""),
            field.text_slot("value").unwrap_or("")
        );
        put_row(out, &text, ink);
    }
}

fn dividers(out: &mut String, split: &Node, palette: &Palette) {
    let rule = Look::plain(palette.line).on(palette.line);
    let origin = split.geometry;
    let mut panes = split.children.iter().map(|c| c.geometry);
    let Some(first) = panes.next() else {
        return;
    };
    for pane in panes {
        if pane.x() == first.x() {
            // a stacked split: a horizontal rule on the row above the pane
            let y = pane.y().saturating_sub(1);
            put(out, origin.x(), y, origin.width(), 1, "", rule);
        } else {
            let x = pane.x().saturating_sub(1);
            put(out, x, origin.y(), 1, origin.height(), "", rule);
        }
    }
}

fn workbench(out: &mut String, bench: &Node, palette: &Palette) {
    let Some(side) = bench
        .number_slot("side-width")
        .and_then(|n| u32::try_from(n).ok())
    else {
        return;
    };
    let area = bench.geometry;
    if side == 0 || side > area.width() {
        return;
    }
    let rule = Look::plain(palette.line).on(palette.line);
    let x = area
        .x()
        .saturating_add(i32::try_from(side - 1).unwrap_or(0));
    put(out, x, area.y(), 1, area.height(), "", rule);
}
