//! Metadados estáticos e formatos de saída padrão para as ferramentas do RustHub.

use serde::Serialize;

/// Metadados exibidos no Hub TUI, na listagem CLI (`rusthub tools`) e na ajuda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ToolDescriptor {
    /// Identificador curto usado como subcomando na CLI (ex.: `"ports"`, `"sweep"`).
    pub id: &'static str,
    /// Nome amigável exibido nas abas e cabeçalhos (ex.: `"PortGuard"`, `"DevSweep"`).
    pub display_name: &'static str,
    /// Resumo curto de uma linha sobre o propósito da ferramenta.
    pub summary: &'static str,
    /// Versão da ferramenta (normalmente `env!("CARGO_PKG_VERSION")`).
    pub version: &'static str,
}

/// Formato de saída padrão para comandos não interativos na CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
}
