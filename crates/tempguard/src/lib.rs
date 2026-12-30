//! # `tempguard`
//!
//! Módulo para visualização e limpeza segura de arquivos temporários do sistema,
//! caches de navegadores e caches globais de desenvolvimento no Windows.
//! Implementado 100% em Rust seguro (`unsafe_code = "deny"`).

pub mod cleaner;
pub mod domain;
pub mod error;
pub mod guard;
pub mod locations;
pub mod scanner;

#[cfg(feature = "gui")]
pub mod gui;

use rusthub_core::ToolDescriptor;

/// Descritor oficial do TempGuard no registro do RustHub.
pub const DESCRIPTOR: ToolDescriptor = ToolDescriptor {
    id: "temp",
    display_name: "TempGuard",
    summary: "Visualiza e limpa arquivos temporários do sistema, navegadores e caches globais",
    version: env!("CARGO_PKG_VERSION"),
};
