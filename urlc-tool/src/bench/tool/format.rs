//! Formatting.

/// The width of cells.
const CELL_WIDTH: usize = 12;

/// Format an [`u64`] for display in a markdown table cell.
pub fn format_u64_cell(x: u64) -> String {
    let mut ret = format!("{x}");
    let mut i = ret.len();
    while i > 3 {
        i -= 3;
        ret.insert(i, ',');
    }
    ret.insert(0, '`');
    ret.push('`');
    pad_for_cell(&mut ret);
    ret
}

/// Format an [`f64`] for display in a markdown table cell.
pub fn format_f64_cell(x: f64) -> String {
    let mut ret = format!("{x:.1}");
    ret.insert(0, '`');
    ret.push('`');
    pad_for_cell(&mut ret);
    ret
}

/// Right-pad a [`String`] with spaces until it's at least [`CELL_WIDTH`] wide.
fn pad_for_cell(ret: &mut String) {
    while ret.len() < CELL_WIDTH {
        ret.insert(0, ' ');
    }
}
