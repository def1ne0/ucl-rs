use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser};

mod cli;

fn main() -> ExitCode {
    let cli = cli::Cli::parse();

    match cli.command {
        Some(cli::Command::Rules) => cli::list_rules(),
        None => {
            let paths = if cli.paths.is_empty() { vec![PathBuf::from(".")] } else { cli.paths };
            ExitCode::SUCCESS
        }
    }
}
