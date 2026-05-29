use anyhow::Result;
use serde::Serialize;
use std::path::Path;

use super::common::{count_formulas, merged_ranges, read_book};

#[derive(Serialize)]
struct SheetReport {
    name: String,
    rows: u32,
    cols: u32,
    headers: Vec<String>,
    formula_cells: usize,
    merged_ranges: Vec<String>,
    sample: Vec<Vec<String>>,
}

#[derive(Serialize)]
struct Report {
    file: String,
    sheets: Vec<String>,
    details: Vec<SheetReport>,
}

pub fn run(file: &Path, sheet: Option<&str>, sample: usize, json: bool) -> Result<()> {
    let book = read_book(file)?;
    let all_names: Vec<String> = book.get_sheet_collection().iter().map(|s| s.get_name().to_string()).collect();
    let targets: Vec<&str> = match sheet {
        Some(s) => vec![s],
        None => all_names.iter().map(String::as_str).collect(),
    };

    let mut details = Vec::with_capacity(targets.len());
    for name in targets {
        let ws = super::common::sheet_by_name(&book, name)?;
        let max_col = ws.get_highest_column();
        let max_row = ws.get_highest_row();
        let (headers, data) = super::common::sheet_as_strings(ws);
        let sample_rows: Vec<Vec<String>> = data.into_iter().take(sample).collect();
        details.push(SheetReport {
            name: name.to_string(),
            rows: max_row,
            cols: max_col,
            headers,
            formula_cells: count_formulas(ws),
            merged_ranges: merged_ranges(ws),
            sample: sample_rows,
        });
    }

    let report = Report {
        file: file.display().to_string(),
        sheets: all_names,
        details,
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("file: {}", report.file);
        println!("sheets ({}): {}", report.sheets.len(), report.sheets.join(", "));
        for s in &report.details {
            println!("\n── {} ──", s.name);
            println!(
                "  rows={}  cols={}  formulas={}  merges={}",
                s.rows,
                s.cols,
                s.formula_cells,
                s.merged_ranges.len()
            );
            println!("  headers: {:?}", s.headers);
            if !s.merged_ranges.is_empty() {
                let preview: Vec<&String> = s.merged_ranges.iter().take(5).collect();
                let suffix = if s.merged_ranges.len() > 5 { " …" } else { "" };
                let strs: Vec<&str> = preview.iter().map(|s| s.as_str()).collect();
                println!("  merged: {}{}", strs.join(", "), suffix);
            }
            if !s.sample.is_empty() {
                println!("  sample (first {}):", s.sample.len());
                for row in &s.sample {
                    println!("    {:?}", row);
                }
            }
        }
    }
    Ok(())
}
