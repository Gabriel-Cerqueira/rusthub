//! Entrypoint unificado do binario `rusthub`.

mod cli;
mod hub;
mod registry;

use anyhow::Result;
use clap::Parser;
use cli::{RootCommand, RustHubCli};

fn main() -> Result<()> {
    let parsed = RustHubCli::parse();

    match parsed.command {
        Some(RootCommand::Ports(args)) => {
            if args.wants_tui() {
                hub::run_hub(Some(portguard::DESCRIPTOR.id), None)
            } else {
                portguard::cli::run(args)
            }
        }
        Some(RootCommand::Sweep(args)) => {
            if let Some(path) = args.tui_path() {
                hub::run_hub(Some(devsweep::DESCRIPTOR.id), Some(path))
            } else {
                match args.command {
                    Some(devsweep::cli::DevSweepCommands::Scan(scan_args)) => {
                        devsweep::cli::run_scan_command(scan_args)
                    }
                    Some(devsweep::cli::DevSweepCommands::Clean(clean_args)) => {
                        devsweep::cli::run_clean_command(clean_args)
                    }
                    _ => Ok(()),
                }
            }
        }
        Some(RootCommand::Tools { json }) => print_tools(json),
        None => hub::run_hub(None, None),
    }
}

fn print_tools(json: bool) -> Result<()> {
    let tools = registry::registered_descriptors();

    if json {
        println!("{}", serde_json::to_string_pretty(&tools)?);
        return Ok(());
    }

    println!("{:<10} {:<16} {:<10} SUMMARY", "ID", "NAME", "VERSION");
    println!("{}", "-".repeat(78));
    for tool in tools {
        println!(
            "{:<10} {:<16} v{:<9} {}",
            tool.id, tool.display_name, tool.version, tool.summary
        );
    }

    Ok(())
}
