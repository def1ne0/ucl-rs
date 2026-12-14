use std::path::PathBuf;
use std::process::ExitCode;

use ucl_rules::core::{all_rules};
use clap::{Parser, Subcommand};

use ucl_rules::core::{Lang, Severity};
use ucl_rules::rule::Rule;

#[derive(Parser, Debug)]
#[command(
    name = "ucl",
    version,
    about = "Unified Config Linter — lints .env files and Dockerfiles",
    long_about = None,
    after_help = "Exit codes: 0 clean, 1 findings, 2 usage error.\n\
                  Examples:\n  \
                  ucl src/ .env Dockerfile\n  \
                  ucl --fix            # lint and auto-fix the current directory\n  \
                  ucl --rules ENV003,DOCK002   # run a subset of rules\n  \
                  ucl rules            # list all rules"
)]
pub(crate) struct Cli {
    pub paths: Vec<PathBuf>,

    #[arg(long)]
    pub fix: bool,

    #[arg(long, value_delimiter = ',')]
    pub rules: Option<Vec<String>>,

    #[arg(long, value_delimiter = ',')]
    pub skip: Vec<String>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Command {
    Rules,
}

pub(crate) fn list_rules() -> ExitCode {
    println!("{:<8} {:<7} {:<8} {}", "ID", "LANG", "SEVERITY", "DESCRIPTION");

    for rule in all_rules() {
        let lang = match rule.lang() {
            Lang::Env => "env",
            Lang::Docker => "docker",
        };
        let sev = match rule.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Advice => "advice",
        };
        println!("{:<8} {:<7} {:<8} {}", rule.id(), lang, sev, rule.desc());
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cli_parsing() {
        // bare `ucl` -> lint the current directory
        let cli = Cli::try_parse_from(["ucl"]).unwrap();
        assert!(cli.command.is_none() && cli.paths.is_empty() && !cli.fix);
        // paths + flags in any order
        let cli = Cli::try_parse_from(["ucl", "--fix", "a", "b"]).unwrap();
        assert!(cli.fix);
        assert_eq!(cli.paths, vec![PathBuf::from("a"), PathBuf::from("b")]);
        assert!(cli.rules.is_none());
        assert!(cli.skip.is_empty());
        // comma-separated rule filter
        let cli = Cli::try_parse_from(["ucl", "--rules", "ENV003,ENV009"]).unwrap();
        assert_eq!(cli.rules.unwrap(), vec!["ENV003".to_string(), "ENV009".to_string()]);
        // subcommand
        let cli = Cli::try_parse_from(["ucl", "rules"]).unwrap();
        assert!(matches!(cli.command, Some(Command::Rules)));
    }
}

