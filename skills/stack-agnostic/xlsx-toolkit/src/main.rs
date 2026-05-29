use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;

#[derive(Parser)]
#[command(name = "xlsx-toolkit", about = "Read, write, convert, diff, and analyze .xlsx files")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Describe a workbook: sheets, dimensions, headers, formulas, merges, sample rows.
    Inspect {
        file: PathBuf,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long, default_value_t = 3)]
        sample: usize,
        #[arg(long)]
        json: bool,
    },
    /// Convert a sheet (or all sheets) to CSV.
    ToCsv {
        file: PathBuf,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value = ",")]
        delimiter: String,
    },
    /// Build a new workbook from a JSON spec (stdin if --spec omitted).
    Write {
        #[arg(long)]
        spec: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Diff two workbooks sheet-by-sheet, row-by-row.
    Diff {
        left: PathBuf,
        right: PathBuf,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Per-column fill coverage of a sheet (data-quality view).
    Coverage {
        file: PathBuf,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        threshold: f64,
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect { file, sheet, sample, json } => commands::inspect::run(&file, sheet.as_deref(), sample, json),
        Command::ToCsv { file, sheet, out, delimiter } => commands::to_csv::run(&file, sheet.as_deref(), out.as_deref(), &delimiter),
        Command::Write { spec, out } => commands::write::run(spec.as_deref(), &out),
        Command::Diff { left, right, key, sheet, json } => commands::diff::run(&left, &right, key.as_deref(), sheet.as_deref(), json),
        Command::Coverage { file, sheet, threshold, json } => commands::coverage::run(&file, sheet.as_deref(), threshold, json),
    }
}
