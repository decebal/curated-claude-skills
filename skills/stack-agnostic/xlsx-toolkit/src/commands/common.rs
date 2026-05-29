use anyhow::{anyhow, Result};
use std::path::Path;
use umya_spreadsheet::{reader, Spreadsheet, Worksheet};

pub fn read_book(path: &Path) -> Result<Spreadsheet> {
    reader::xlsx::read(path).map_err(|e| anyhow!("read {}: {:?}", path.display(), e))
}

pub fn sheet_by_name<'a>(book: &'a Spreadsheet, name: &str) -> Result<&'a Worksheet> {
    book.get_sheet_by_name(name)
        .ok_or_else(|| anyhow!("sheet not found: {}", name))
}

/// Pull a sheet's data as rows of trimmed string values, plus the inferred
/// header row. `(headers, rows)` — rows excludes the header.
pub fn sheet_as_strings(ws: &Worksheet) -> (Vec<String>, Vec<Vec<String>>) {
    let max_col = ws.get_highest_column();
    let max_row = ws.get_highest_row();
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(max_row as usize);
    for r in 1..=max_row {
        let mut row = Vec::with_capacity(max_col as usize);
        for c in 1..=max_col {
            row.push(cell_string(ws, c, r));
        }
        rows.push(row);
    }
    let headers = rows.first().cloned().unwrap_or_default();
    let data = if rows.is_empty() { Vec::new() } else { rows[1..].to_vec() };
    (headers, data)
}

pub fn cell_string(ws: &Worksheet, col: u32, row: u32) -> String {
    ws.get_cell((col, row))
        .map(|c| c.get_value().to_string())
        .unwrap_or_default()
}

pub fn count_formulas(ws: &Worksheet) -> usize {
    let mut n = 0;
    let max_col = ws.get_highest_column();
    let max_row = ws.get_highest_row();
    for r in 1..=max_row {
        for c in 1..=max_col {
            if let Some(cell) = ws.get_cell((c, r)) {
                if !cell.get_formula().is_empty() {
                    n += 1;
                }
            }
        }
    }
    n
}

pub fn merged_ranges(ws: &Worksheet) -> Vec<String> {
    ws.get_merge_cells()
        .iter()
        .map(|r| r.get_range())
        .collect()
}
