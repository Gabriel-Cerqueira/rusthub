//! Roteador CLI raiz do RustHub compondo os subcomandos de cada crate.

use clap::{Parser, Subcommand};
use devsweep::cli::DevSweepArgs;
use portguard::cli::PortGuardArgs;

#[derive(Parser, Debug)]
#[command(
    name = "rusthub",
    version,
    about = "RustHub - Suite modular de ferramentas Rust para desenvolvedores",
    long_about = "RustHub unifica ferramentas de produtividade em Rust (PortGuard, DevSweep e futuras extensoes) em um unico Hub TUI e CLI."
)]
pub struct RustHubCli {
    #[command(subcommand)]
    pub command: Option<RootCommand>,
}

#[derive(Subcommand, Debug)]
pub enum RootCommand {
    /// Monitoramento e gerenciamento de portas e processos (PortGuard)
    Ports(PortGuardArgs),

    /// Varredura e limpeza segura de caches de build (DevSweep)
    Sweep(DevSweepArgs),

    /// Lista todas as ferramentas registradas no RustHub
    Tools {
        /// Emite a lista em formato JSON estruturado
        #[arg(long)]
        json: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_definition_is_valid() {
        RustHubCli::command().debug_assert();
    }
}
