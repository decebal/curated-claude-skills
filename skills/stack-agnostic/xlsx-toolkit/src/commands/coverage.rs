use anyhow::Result;
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

use super::common::{read_book, sheet_as_strings};

#[derive(Serialize)]
struct ColumnReport {
    header: String,
    filled: usize,
    total: usize,
    ratio: f64,
    distinct: usize,
    sample: Vec<String>,
}

#[derive(Serialize)]
struct SheetReport {
    sheet: String,
    total_rows: usize,
    columns: Vec<ColumnReport>,
}

pub fn run(file: &Path, sheet: Option<&str>, threshold: f64, json: bool) -> Result<()> {
    let book = read_book(file)?;
    let names: Vec<String> = match sheet {
        Some(s) => vec![s.to_string()],
        None => book.get_sheet_collection().iter().map(|s| s.get_name().to_string()).collect(),
    };

    let mut reports = Vec::new();
    for name in &names {
        let ws = super::common::sheet_by_name(&book, name)?;
        let (headers, rows) = sheet_as_strings(ws);
        let total = rows.len();
        let mut columns = Vec::with_capacity(headers.len());
        for (i, header) in headers.iter().enumerate() {
            let mut filled = 0usize;
            let mut distinct: HashSet<String> = HashSet::new();
            let mut sample: Vec<String> = Vec::new();
            for row in &rows {
                let val = row.get(i).cloned().unwrap_or_default();
                if !val.is_empty() {
                    filled += 1;
                    if distinct.len() < 1000 {
                        distinct.insert(val.clone());
                    }
                    if sample.len() < 3 && !sample.contains(&val) {
                        sample.push(val);
                    }
                }
            }
            let ratio = if total > 0 { filled as f64 / total as f64 } else { 0.0 };
            if ratio >= threshold {
                columns.push(ColumnReport {
                    header: header.clone(),
                    filled,
                    total,
                    ratio,
                    distinct: distinct.len(),
                    sample,
                });
            }
        }
        reports.push(SheetReport { sheet: name.clone(), total_rows: total, columns });
    }

    if json {
        println!("{}", serde_json::to_string_pretty(&reports)?);
    } else {
        for r in &reports {
            println!("\n── {} ──  ({} rows)", r.sheet, r.total_rows);
            let widest = r.columns.iter().map(|c| c.header.len()).max().unwrap_or(8).max(8);
            println!(
                "  {:<width$}  filled    %       distinct  sample",
                "column",
                width = widest
            );
            for c in &r.columns {
                let pct = format!("{:>5.1}", c.ratio * 100.0);
                let cnt = format!("{:>8}", format!("{}/{}", c.filled, c.total));
                let dis = format!("{:>8}", c.distinct);
                let sam = c.sample
                    .iter()
                    .map(|v| v.chars().take(20).collect::<String>())
                    .collect::<Vec<_>>()
                    .join(" | ");
                println!("  {:<width$}  {}  {}%  {}  {}", c.header, cnt, pct, dis, sam, width = widest);
            }
        }
    }
    Ok(())
}
