use anyhow::Result;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use super::common::{cell_string, read_book};

pub fn run(file: &Path, sheet: Option<&str>, out: Option<&Path>, delimiter: &str) -> Result<()> {
    let book = read_book(file)?;

    match sheet {
        Some(name) => {
            let ws = super::common::sheet_by_name(&book, name)?;
            let csv = sheet_to_csv(ws, delimiter);
            if let Some(p) = out {
                let mut w = BufWriter::new(File::create(p)?);
                w.write_all(csv.as_bytes())?;
                eprintln!("wrote {} ({} bytes)", p.display(), csv.len());
            } else {
                print!("{}", csv);
            }
        }
        None => {
            let parent = file.parent().unwrap_or_else(|| Path::new("."));
            let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("workbook");
            for ws in book.get_sheet_collection() {
                let name = ws.get_name();
                let safe: String = name
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
                    .collect();
                let path: PathBuf = parent.join(format!("{}.{}.csv", stem, safe));
                let csv = sheet_to_csv(ws, delimiter);
                let mut w = BufWriter::new(File::create(&path)?);
                w.write_all(csv.as_bytes())?;
                eprintln!("wrote {}", path.display());
            }
        }
    }
    Ok(())
}

fn sheet_to_csv(ws: &umya_spreadsheet::Worksheet, delimiter: &str) -> String {
    let max_col = ws.get_highest_column();
    let max_row = ws.get_highest_row();
    let mut out = String::new();
    for r in 1..=max_row {
        let mut blank = true;
        let mut row_buf = String::new();
        for c in 1..=max_col {
            if c > 1 {
                row_buf.push_str(delimiter);
            }
            let val = cell_string(ws, c, r);
            if !val.is_empty() {
                blank = false;
            }
            row_buf.push_str(&escape_csv(&val, delimiter));
        }
        if !blank {
            out.push_str(&row_buf);
            out.push('\n');
        }
    }
    out
}

fn escape_csv(val: &str, delimiter: &str) -> String {
    let needs_quote = val.contains(delimiter) || val.contains('"') || val.contains('\n') || val.contains('\r');
    if needs_quote {
        let escaped = val.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        val.to_string()
    }
}
