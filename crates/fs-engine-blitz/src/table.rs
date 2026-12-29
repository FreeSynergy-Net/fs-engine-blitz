//! The builder of the block `table`: a caption, a head line with a rule under it, then one line per row, the columns of equal width.
//!
//! Pattern: Visitor step (one function over a node, called by the document). The node carries `caption` (text), `columns` (a list of nodes
//! with the text slot `label`) and `rows` (a list of nodes with `cells`, a list of nodes with `label`). A cell is cut at its column by the
//! box, a row with fewer cells than columns leaves the rest empty, a row beyond the height is not drawn. The head is bold and has a rule
//! under it, so the head never rests on weight alone.

use fs_core_engine::{Geometry, Node};

use crate::boxes::{LINE, Look, line, put};
use crate::palette::Palette;

/// The pixels between two columns.
const GAP: u32 = 8;

/// The width of every column and the pixels that are left over (they widen the first columns by one each).
fn widths(total: u32, columns: usize) -> Vec<u32> {
    let Ok(count) = u32::try_from(columns) else {
        return Vec::new();
    };
    if count == 0 {
        return Vec::new();
    }
    let space = total.saturating_sub(GAP.saturating_mul(count - 1));
    let (each, extra) = (space / count, space % count);
    (0..count).map(|at| each + u32::from(at < extra)).collect()
}

/// Writes `cells` side by side on `row` of `area`, each at its column.
fn cells_line(
    out: &mut String,
    area: Geometry,
    row: i32,
    widths: &[u32],
    cells: &[&str],
    look: Look,
) {
    let top = row.saturating_mul(LINE);
    if top.saturating_add(LINE) > i32::try_from(area.height()).unwrap_or(i32::MAX) {
        return;
    }
    let mut x = area.x();
    for (at, width) in widths.iter().enumerate() {
        put(
            out,
            x,
            area.y().saturating_add(top),
            *width,
            u32::try_from(LINE).unwrap_or(0),
            cells.get(at).copied().unwrap_or(""),
            look,
        );
        x = x.saturating_add(i32::try_from(width.saturating_add(GAP)).unwrap_or(0));
    }
}

/// Writes the table of `node`.
pub fn paint(out: &mut String, node: &Node, palette: &Palette) {
    let area = node.geometry;
    if area.width() == 0 || area.height() == 0 {
        return;
    }
    let ink = Look::plain(palette.ink);
    let bold = ink.bold();
    let mut row: i32 = 0;
    if let Some(caption) = node.text_slot("caption") {
        line(out, area, row, caption, bold);
        row += 1;
    }
    let columns: Vec<&str> = node
        .list_slot("columns")
        .iter()
        .map(|c| c.text_slot("label").unwrap_or(""))
        .collect();
    let widths = widths(area.width(), columns.len());
    cells_line(out, area, row, &widths, &columns, bold);
    row += 1;
    let rule_top = row.saturating_mul(LINE);
    if rule_top < i32::try_from(area.height()).unwrap_or(0) {
        let rule = Look::plain(palette.line).on(palette.line);
        put(
            out,
            area.x(),
            area.y().saturating_add(rule_top),
            area.width(),
            1,
            "",
            rule,
        );
        row += 1;
    }
    for table_row in node.list_slot("rows") {
        let cells: Vec<&str> = table_row
            .list_slot("cells")
            .iter()
            .map(|c| c.text_slot("label").unwrap_or(""))
            .collect();
        cells_line(out, area, row, &widths, &cells, ink);
        row += 1;
    }
}
