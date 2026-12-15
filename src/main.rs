use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use pdf_unlock::{default_output_path, unlock_pdf};

const EXIT_ERROR: u8 = 1;
const EXIT_SAME_PATH: u8 = 2;

/// Remove the password from an encrypted PDF (you must know the password).
#[derive(Parser)]
#[command(name = "pdf-unlock", version)]
struct Args {
    /// Encrypted PDF
    input: PathBuf,
    /// Output path (default: <name>_unlocked.pdf)
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Password (else $PDF_PASSWORD, else prompt). Visible in the process list
    /// and shell history; prefer the prompt.
    #[arg(short, long)]
    password: Option<String>,
    /// Overwrite the output file if it exists
    #[arg(short, long)]
    force: bool,
}

fn resolve_password(cli_value: Option<String>) -> std::io::Result<String> {
    if let Some(value) = cli_value {
        return Ok(value);
    }
    match env::var("PDF_PASSWORD") {
        Ok(value) => Ok(value),
        Err(_) => rpassword::prompt_password("PDF password: "),
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn run(args: Args) -> u8 {
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| default_output_path(&args.input));
    if same_file(&args.input, &output) {
        eprintln!("error: output must differ from input: {}", output.display());
        return EXIT_SAME_PATH;
    }
    let password = match resolve_password(args.password) {
        Ok(value) => value,
        Err(error) => return fail(format!("cannot read password: {error}")),
    };
    if args.force {
        let _ = fs::remove_file(&output);
    }
    match unlock_pdf(&args.input, &output, &password) {
        Ok(()) => {
            println!("saved: {}", output.display());
            0
        }
        Err(error) => fail(error.to_string()),
    }
}

fn fail(message: String) -> u8 {
    eprintln!("error: {message}");
    EXIT_ERROR
}

fn main() -> ExitCode {
    ExitCode::from(run(Args::parse()))
}
