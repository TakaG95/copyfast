//! CopyFast: copia e spostamento file veloce per Windows.
//! Senza argomenti apre la GUI; con argomenti usa la CLI (stessi motori).

mod cli;
mod engine;
mod gui;
mod hw;
mod util;

use clap::Parser;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        std::process::exit(gui::run_gui());
    }
    let parsed = cli::Cli::parse();
    std::process::exit(cli::run(parsed));
}
