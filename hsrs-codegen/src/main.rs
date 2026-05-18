#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::dbg_macro,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::wildcard_imports,
    clippy::implicit_clone,
    clippy::str_to_string,
    clippy::clone_on_ref_ptr,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::missing_docs_in_private_items,
    clippy::unwrap_in_result,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::arithmetic_side_effects,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]

use std::path::{Path, PathBuf};

use clap::Parser;
use hsrs_codegen::{haskell, parser};

/// Generate Haskell FFI bindings from hsrs-annotated Rust source files.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Rust source files to process.
    #[arg(required = true)]
    sources: Vec<PathBuf>,

    /// Output file path (prints to stdout if omitted).
    #[arg(short)]
    o: Option<PathBuf>,

    /// Haskell module name for the generated file.
    #[arg(short, long, default_value = "Bindings")]
    module: String,
}

fn main() {
    let cli = Cli::parse();

    let paths: Vec<&Path> = cli.sources.iter().map(PathBuf::as_path).collect();
    let parsed = match parser::parse_files(&paths) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        },
    };

    let output = haskell::generate(&parsed, &cli.module);

    if let Some(out_path) = cli.o {
        std::fs::write(&out_path, &output).unwrap_or_else(|e| {
            eprintln!("Failed to write: {e}");
            std::process::exit(1);
        });
    } else {
        print!("{output}");
    }
}
