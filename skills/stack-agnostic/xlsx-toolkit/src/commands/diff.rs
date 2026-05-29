use anyhow::Result;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use umya_spreadsheet::Spreadsheet;

use super::common::{read_book, sheet_as_strings};

#[derive(Serialize)]
struct RowDiff {
    key: String,
    kind: &'static str, // "added" | "removed" | "changed"
    changed_fields: Vec<String>,
}

#[derive(Serialize)]
struct SheetDiff {
    sheet: String,
    added: usize,
    removed: usize,
    changed: usize,
    sample: Vec<RowDiff>,
}

#[derive(Serialize)]
struct Summary {
    left: String,
    right: String,
    sheets_only_in_left: Vec<String>,
    sheets_only_in_right: Vec<String>,
    diffs: Vec<SheetDiff>,
}

pub fn run(left: &Path, right: &Path, key: Option<&str>, sheet: Option<&str>, json: bool) -> Result<()> {
    let l = read_book(left)?;
    let r = read_book(right)?;

    let l_names: Vec<String> = l.get_sheet_collection().iter().map(|s| s.get_name().to_string()).collect();
    let r_names: Vec<String> = r.get_sheet_collection().iter().map(|s| s.get_name().to_string()).collect();
    let l_set: HashSet<&String> = l_names.iter().collect();
    let r_set: HashSet<&String> = r_names.iter().collect();

    let only_left: Vec<String> = l_names.iter().filter(|n| !r_set.contains(n)).cloned().collect();
    let only_right: Vec<String> = r_names.iter().filter(|n| !l_set.contains(n)).cloned().collect();
    let shared: Vec<String> = l_names.iter().filter(|n| r_set.contains(n)).cloned().collect();

    let targets: Vec<String> = match sheet {
        Some(s) => vec![s.to_string()],
        None => shared,
    };

    let mut sheet_diffs = Vec::new();
    for name in &targets {
        sheet_diffs.push(diff_one_sheet(&l, &r, name, key)?);
    }

    let summary = Summary {
        left: left.display().to_string(),
        right: right.display().to_string(),
        sheets_only_in_left: only_left,
        sheets_only_in_right: only_right,
        diffs: sheet_diffs,
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        println!("left:  {}", summary.left);
        println!("right: {}", summary.right);
        if !summary.sheets_only_in_left.is_empty() {
            println!("only in left:  {}", summary.sheets_only_in_left.join(", "));
        }
        if !summary.sheets_only_in_right.is_empty() {
            println!("only in right: {}", summary.sheets_only_in_right.join(", "));
        }
        for d in &summary.diffs {
            println!("\n── {} ──  +{}  -{}  ~{}", d.sheet, d.added, d.removed, d.changed);
            for r in &d.sample {
                match r.kind {
                    "added" => println!("  + {}", r.key),
                    "removed" => println!("  - {}", r.key),
                    "changed" => println!("  ~ {}: {}", r.key, r.changed_fields.join(", ")),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn diff_one_sheet(l: &Spreadsheet, r: &Spreadsheet, name: &str, key_col: Option<&str>) -> Result<SheetDiff> {
    let l_ws = l.get_sheet_by_name(name);
    let r_ws = r.get_sheet_by_name(name);
    let (l_headers, l_rows) = match l_ws {
        Some(ws) => sheet_as_strings(ws),
        None => (Vec::new(), Vec::new()),
    };
    let (r_headers, r_rows) = match r_ws {
        Some(ws) => sheet_as_strings(ws),
        None => (Vec::new(), Vec::new()),
    };

    let mut diffs: Vec<RowDiff> = Vec::new();
    let (mut added, mut removed, mut changed) = (0usize, 0usize, 0usize);

    if let Some(key) = key_col {
        let l_idx = l_headers.iter().position(|h| h == key);
        let r_idx = r_headers.iter().position(|h| h == key);
        if l_idx.is_none() || r_idx.is_none() {
            // Fall back to positional if key column missing on either side.
            return positional_diff(name, &l_headers, &l_rows, &r_headers, &r_rows);
        }
        let li = l_idx.unwrap();
        let ri = r_idx.unwrap();

        let l_map: HashMap<String, &Vec<String>> = l_rows.iter().filter_map(|row| row.get(li).map(|k| (k.clone(), row))).collect();
        let r_map: HashMap<String, &Vec<String>> = r_rows.iter().filter_map(|row| row.get(ri).map(|k| (k.clone(), row))).collect();

        for (k, lrow) in &l_map {
            match r_map.get(k) {
                None => {
                    removed += 1;
                    diffs.push(RowDiff { key: k.clone(), kind: "removed", changed_fields: vec![] });
                }
                Some(rrow) => {
                    let fields = changed_fields(&l_headers, lrow, &r_headers, rrow);
                    if !fields.is_empty() {
                        changed += 1;
                        diffs.push(RowDiff { key: k.clone(), kind: "changed", changed_fields: fields });
                    }
                }
            }
        }
        for (k, _) in &r_map {
            if !l_map.contains_key(k) {
                added += 1;
                diffs.push(RowDiff { key: k.clone(), kind: "added", changed_fields: vec![] });
            }
        }
    } else {
        return positional_diff(name, &l_headers, &l_rows, &r_headers, &r_rows);
    }

    diffs.truncate(10);
    Ok(SheetDiff { sheet: name.to_string(), added, removed, changed, sample: diffs })
}

fn positional_diff(
    name: &str,
    l_headers: &[String],
    l_rows: &[Vec<String>],
    r_headers: &[String],
    r_rows: &[Vec<String>],
) -> Result<SheetDiff> {
    let n = l_rows.len().max(r_rows.len());
    let (mut added, mut removed, mut changed) = (0usize, 0usize, 0usize);
    let mut diffs: Vec<RowDiff> = Vec::new();
    for i in 0..n {
        let label = format!("row {}", i + 2);
        match (l_rows.get(i), r_rows.get(i)) {
            (None, Some(_)) => {
                added += 1;
                diffs.push(RowDiff { key: label, kind: "added", changed_fields: vec![] });
            }
            (Some(_), None) => {
                removed += 1;
                diffs.push(RowDiff { key: label, kind: "removed", changed_fields: vec![] });
            }
            (Some(lr), Some(rr)) => {
                let fields = changed_fields(l_headers, lr, r_headers, rr);
                if !fields.is_empty() {
                    changed += 1;
                    diffs.push(RowDiff { key: label, kind: "changed", changed_fields: fields });
                }
            }
            (None, None) => {}
        }
    }
    diffs.truncate(10);
    Ok(SheetDiff { sheet: name.to_string(), added, removed, changed, sample: diffs })
}

fn changed_fields(l_headers: &[String], l: &[String], r_headers: &[String], r: &[String]) -> Vec<String> {
    let max = l.len().max(r.len());
    let mut out = Vec::new();
    for i in 0..max {
        let lv = l.get(i).map(String::as_str).unwrap_or("");
        let rv = r.get(i).map(String::as_str).unwrap_or("");
        if lv != rv {
            let name = l_headers
                .get(i)
                .or_else(|| r_headers.get(i))
                .cloned()
                .unwrap_or_else(|| format!("col{}", i + 1));
            out.push(name);
        }
    }
    out
}
