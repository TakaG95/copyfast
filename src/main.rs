//! CopyFast: copia e spostamento file veloce per Windows.
//! Senza argomenti apre la GUI; con argomenti usa la CLI (stessi motori).

use clap::Parser;
use copyfast::{cli, gui};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        std::process::exit(gui::run_gui());
    }
    let parsed = cli::Cli::parse();
    std::process::exit(cli::run(parsed));
}
