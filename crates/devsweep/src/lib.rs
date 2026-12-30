//! # `devsweep`
//!
//! Scanner e limpador seguro de artefatos de build multiecossistema.
//! Integrável ao Hub do **RustHub** e compilável como binário standalone (`--features standalone`).

pub mod cleaner;
pub mod error;
pub mod scanner;

#[cfg(feature = "cli")]
pub mod cli;

#[cfg(feature = "tui")]
pub mod tui;

#[cfg(feature = "gui")]
pub mod gui;

#[cfg(feature = "tui")]
pub use crate::tui as ui;

use rusthub_core::ToolDescriptor;

/// Descritor oficial do DevSweep no registro do RustHub.
pub const DESCRIPTOR: ToolDescriptor = ToolDescriptor {
    id: "sweep",
    display_name: "DevSweep",
    summary: "Detecta e limpa caches de build (target, node_modules, .venv, build) com seguranca",
    version: env!("CARGO_PKG_VERSION"),
};
