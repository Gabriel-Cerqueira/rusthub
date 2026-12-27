use clap::{Args, Subcommand, ValueEnum};
use std::path::PathBuf;

/// Argumentos componiveis tanto no binario standalone quanto no Hub `rusthub sweep`.
#[derive(Args, Debug, Clone)]
pub struct DevSweepArgs {
    #[command(subcommand)]
    pub command: Option<DevSweepCommands>,

    /// Caminho alvo ao iniciar o modo TUI padrao
    #[arg(value_name = "PATH", global = false)]
    pub default_path: Option<PathBuf>,
}

impl DevSweepArgs {
    /// Retorna o caminho alvo caso deva abrir a TUI (`None` para `scan`/`clean`).
    pub fn tui_path(&self) -> Option<PathBuf> {
        match &self.command {
            Some(DevSweepCommands::Tui(args)) => Some(args.path.clone()),
            None => Some(
                self.default_path
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(".")),
            ),
            Some(DevSweepCommands::Scan(_) | DevSweepCommands::Clean(_)) => None,
        }
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum DevSweepCommands {
    /// Abre a interface interativa de terminal (padrao)
    Tui(PathArgs),

    /// Executa varredura e exibe relatorio formatado no terminal
    Scan(ScanArgs),

    /// Limpa artefatos de build diretamente pela linha de comando
    Clean(CleanArgs),
}

#[derive(Args, Debug, Clone)]
pub struct PathArgs {
    /// Diretorio alvo para varredura
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args, Debug, Clone)]
pub struct ScanArgs {
    /// Diretorio alvo para varredura
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// Filtra por ecossistema
    #[arg(short = 't', long = "type", value_enum)]
    pub ecosystem: Option<CliEcosystem>,

    /// Exibe apenas projetos inativos ha pelo menos N dias
    #[arg(long = "older-than", value_name = "DAYS")]
    pub older_than: Option<i64>,

    /// Emite o relatorio em formato JSON estruturado
    #[arg(long = "json")]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct CleanArgs {
    /// Diretorio alvo para varredura e limpeza
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// Seleciona todos os projetos encontrados
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// Filtra por ecossistema
    #[arg(short = 't', long = "type", value_enum)]
    pub ecosystem: Option<CliEcosystem>,

    /// Limpa apenas projetos inativos ha mais de N dias
    #[arg(long = "older-than", value_name = "DAYS")]
    pub older_than: Option<i64>,

    /// Usa exclusao permanente em vez da Lixeira do sistema
    #[arg(long = "permanent")]
    pub permanent: bool,

    /// Simula a limpeza sem modificar arquivos
    #[arg(long = "dry-run")]
    pub dry_run: bool,

    /// Ignora prompt de confirmacao interativo
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliEcosystem {
    Rust,
    Node,
    Python,
    Java,
    Dotnet,
    Cpp,
    Flutter,
    Elixir,
    Php,
}

impl CliEcosystem {
    pub fn to_scanner_ecosystem(self) -> crate::scanner::model::Ecosystem {
        match self {
            CliEcosystem::Rust => crate::scanner::model::Ecosystem::Rust,
            CliEcosystem::Node => crate::scanner::model::Ecosystem::Node,
            CliEcosystem::Python => crate::scanner::model::Ecosystem::Python,
            CliEcosystem::Java => crate::scanner::model::Ecosystem::GradleJava,
            CliEcosystem::Dotnet => crate::scanner::model::Ecosystem::DotNet,
            CliEcosystem::Cpp => crate::scanner::model::Ecosystem::CppCmake,
            CliEcosystem::Flutter => crate::scanner::model::Ecosystem::FlutterDart,
            CliEcosystem::Elixir => crate::scanner::model::Ecosystem::Elixir,
            CliEcosystem::Php => crate::scanner::model::Ecosystem::PhpComposer,
        }
    }
}
