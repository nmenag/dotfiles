use anyhow::Result;
use clap::Parser;
use colored::Colorize;

use mena::cli::{Cli, Commands};
use mena::commands::{handle_core, handle_doctor, handle_install, handle_list, handle_os, handle_update};
use mena::system::detector::SystemInfo;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let system = SystemInfo::detect();

    let result = match cli.command {
        Some(Commands::Install { category, core, dry_run, yes }) => {
            if core || category.as_deref().map(|s| s.eq_ignore_ascii_case("core")).unwrap_or(false) {
                handle_core(dry_run)
            } else {
                handle_install(category, dry_run, yes, &system)
            }
        }
        Some(Commands::Core { dry_run }) => {
            handle_core(dry_run)
        }
        Some(Commands::List { category, json }) => {
            handle_list(category, json, &system)
        }
        Some(Commands::Doctor) => {
            handle_doctor(&system)
        }
        Some(Commands::Os { json }) => {
            handle_os(json, &system)
        }
        Some(Commands::Update) => {
            handle_update(&system)
        }
        None => {
            // Default behavior: launch full interactive wizard
            handle_install(None, false, false, &system)
        }
    };

    if let Err(err) = result {
        eprintln!("\n{} {:#}", "ERROR:".red().bold(), err);
        std::process::exit(1);
    }

    Ok(())
}
