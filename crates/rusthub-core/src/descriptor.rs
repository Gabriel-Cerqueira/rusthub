//! Metadados estaticos e formatos de saida padrao para ferramentas do RustHub.

use serde::Serialize;

/// Metadados estaticos exibidos no Hub TUI, na CLI (`rusthub tools`) e nos modais de ajuda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ToolDescriptor {
    /// Identificador curto usado em subcomandos CLI (ex.: `"ports"`, `"sweep"`).
    pub id: &'static str,
    /// Nome amigavel exibido em abas e cabecalhos (ex.: `"PortGuard"`, `"DevSweep"`).
    pub display_name: &'static str,
    /// Descricao concisa de uma linha.
    pub summary: &'static str,
    /// Versao da ferramenta (tipicamente `env!("CARGO_PKG_VERSION")`).
    pub version: &'static str,
}

/// Formato de saida padrao para comandos CLI nao interativos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
}
