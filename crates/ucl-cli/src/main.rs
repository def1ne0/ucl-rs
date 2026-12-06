use std::path::PathBuf;
use std::process::ExitCode;
use clap::{Parser};
use lint_pipeline::{run_lint};

mod cli;
mod lint_pipeline;
mod file_discovery;
mod diagnostic_rendering;

fn main() -> ExitCode {
    let cli = cli::Cli::parse();

    match cli.command {
        Some(cli::Command::Rules) => cli::list_rules(),
        None => {
            let paths = if cli.paths.is_empty() { vec![PathBuf::from(".")] } else { cli.paths };
            run_lint(&paths, cli.fix, cli.rules.as_deref(), &cli.skip)
        }
    }
}
