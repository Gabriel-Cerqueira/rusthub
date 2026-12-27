//! Binario standalone do DevSweep (`cargo run -p devsweep --features standalone`).

use anyhow::Result;
use clap::Parser;
use devsweep::cli::{self, DevSweepArgs, DevSweepCommands};
use devsweep::tui::{App, run_tui};

#[derive(Parser, Debug)]
#[command(
    name = "devsweep",
    author = "Gabriel Cerqueira",
    version,
    about = "Fast, safe disk cleaner and visualizer for developer build caches and artifacts"
)]
struct StandaloneCli {
    #[command(flatten)]
    args: DevSweepArgs,
}

fn main() -> Result<()> {
    let cli = StandaloneCli::parse();

    match cli.args.command {
        Some(DevSweepCommands::Scan(args)) => cli::run_scan_command(args),
        Some(DevSweepCommands::Clean(args)) => cli::run_clean_command(args),
        Some(DevSweepCommands::Tui(args)) => run_tui(App::new(args.path)),
        None => {
            let path = cli
                .args
                .default_path
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            run_tui(App::new(path))
        }
    }
}
