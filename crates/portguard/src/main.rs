//! Binario standalone do PortGuard (`cargo run -p portguard --features standalone`).

use anyhow::Result;
use clap::Parser;
use portguard::cli::{self, PortGuardArgs};

#[derive(Parser, Debug)]
#[command(
    name = "portguard",
    version,
    about = "Guardiao nativo de portas e processos de desenvolvimento no Windows"
)]
struct StandaloneCli {
    #[command(flatten)]
    args: PortGuardArgs,
}

fn main() -> Result<()> {
    let cli = StandaloneCli::parse();

    if cli.args.wants_tui() {
        portguard::tui::run_standalone_tui()
    } else {
        cli::run(cli.args)
    }
}
