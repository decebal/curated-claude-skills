use anyhow::{anyhow, Result};
use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::path::Path;
use umya_spreadsheet::{new_file, writer, Coordinate, Pane, PaneStateValues, SheetView, Worksheet};

#[derive(Deserialize)]
struct Spec {
    sheets: Vec<SheetSpec>,
}

#[derive(Deserialize)]
struct SheetSpec {
    name: String,
    #[serde(default)]
    headers: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<CellSpec>>,
    #[serde(default)]
    freeze_header: bool,
    #[serde(default)]
    autofilter: bool,
    #[serde(default)]
    column_widths: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CellSpec {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
    Object {
        v: serde_json::Value,
        #[serde(default)]
        f: Option<String>,
        #[serde(default)]
        t: Option<String>,
    },
}

pub fn run(spec_path: Option<&Path>, out: &Path) -> Result<()> {
    let raw = match spec_path {
        Some(p) => fs::read_to_string(p)?,
        None => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            s
        }
    };
    let spec: Spec = serde_json::from_str(&raw)?;
    if spec.sheets.is_empty() {
        return Err(anyhow!("spec.sheets is empty"));
    }

    let mut book = new_file();
    // umya creates a default sheet on new_file() — drop it so user-provided sheets are clean.
    if let Some(default_name) = book.get_sheet_collection().first().map(|s| s.get_name().to_string()) {
        let _ = book.remove_sheet_by_name(&default_name);
    }

    for sheet_spec in &spec.sheets {
        let trimmed: String = sheet_spec.name.chars().take(31).collect();
        let ws = book.new_sheet(&trimmed).map_err(|e| anyhow!("add sheet {}: {}", trimmed, e))?;
        populate_sheet(ws, sheet_spec)?;
    }

    writer::xlsx::write(&book, out).map_err(|e| anyhow!("write {}: {:?}", out.display(), e))?;
    eprintln!("wrote {} ({} sheets)", out.display(), spec.sheets.len());
    Ok(())
}

fn populate_sheet(ws: &mut Worksheet, sheet: &SheetSpec) -> Result<()> {
    let header_offset: u32 = if sheet.headers.is_empty() { 0 } else { 1 };

    for (c, header) in sheet.headers.iter().enumerate() {
        let col = (c as u32) + 1;
        ws.get_cell_mut((col, 1u32)).set_value(header.as_str());
    }

    for (r, row) in sheet.rows.iter().enumerate() {
        let row_idx = (r as u32) + 1 + header_offset;
        for (c, cell) in row.iter().enumerate() {
            let col = (c as u32) + 1;
            apply_cell(ws, col, row_idx, cell);
        }
    }

    let last_col = sheet
        .headers
        .len()
        .max(sheet.rows.iter().map(|r| r.len()).max().unwrap_or(0)) as u32;

    if sheet.freeze_header && !sheet.headers.is_empty() {
        let mut pane = Pane::default();
        pane.set_state(PaneStateValues::Frozen);
        pane.set_vertical_split(1.0);
        let mut coord = Coordinate::default();
        coord.set_coordinate("A2");
        pane.set_top_left_cell(coord);

        let views = ws.get_sheet_views_mut();
        let list = views.get_sheet_view_list_mut();
        if let Some(view) = list.first_mut() {
            view.set_pane(pane);
        } else {
            let mut view = SheetView::default();
            view.set_pane(pane);
            views.add_sheet_view_list_mut(view);
        }
    }
    if sheet.autofilter && !sheet.headers.is_empty() && last_col > 0 {
        let last_col_letter = col_letter(last_col);
        let range = format!("A1:{}1", last_col_letter);
        ws.set_auto_filter(range);
    }
    if !sheet.column_widths.is_empty() {
        for (c, wch) in sheet.column_widths.iter().enumerate() {
            let letter = col_letter((c as u32) + 1);
            let col = ws.get_column_dimension_mut(&letter);
            col.set_width(*wch);
        }
    }
    Ok(())
}

fn apply_cell(ws: &mut Worksheet, col: u32, row: u32, spec: &CellSpec) {
    let cell = ws.get_cell_mut((col, row));
    match spec {
        CellSpec::String(s) => {
            cell.set_value(s.as_str());
        }
        CellSpec::Number(n) => {
            cell.set_value_number(*n);
        }
        CellSpec::Bool(b) => {
            cell.set_value_bool(*b);
        }
        CellSpec::Null => {
            // leave empty
        }
        CellSpec::Object { v, f, t } => {
            // Set value first — set_value{,_number,_bool} all call remove_formula() —
            // then attach the formula so both <v> and <f> end up in the XML.
            match (t.as_deref(), v) {
                (Some("n"), serde_json::Value::Number(n)) => {
                    cell.set_value_number(n.as_f64().unwrap_or(0.0));
                }
                (Some("b"), serde_json::Value::Bool(b)) => {
                    cell.set_value_bool(*b);
                }
                (Some("s"), v) => {
                    cell.set_value(v.to_string());
                }
                _ => match v {
                    serde_json::Value::String(s) => {
                        cell.set_value(s.as_str());
                    }
                    serde_json::Value::Number(n) => {
                        cell.set_value_number(n.as_f64().unwrap_or(0.0));
                    }
                    serde_json::Value::Bool(b) => {
                        cell.set_value_bool(*b);
                    }
                    serde_json::Value::Null => {}
                    other => {
                        cell.set_value(other.to_string());
                    }
                },
            }
            if let Some(formula) = f {
                cell.set_formula(formula.as_str());
            }
        }
    }
}

fn col_letter(mut n: u32) -> String {
    let mut s = String::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        s.insert(0, (b'A' + rem as u8) as char);
        n = (n - 1) / 26;
    }
    s
}
