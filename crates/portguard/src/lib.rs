//! # `portguard`
//!
//! Utilitário modular para inspeção e gerenciamento de portas TCP/UDP e processos de
//! desenvolvimento. Pode ser usado como biblioteca, integrado ao Hub do **RustHub** ou
//! compilado como binário standalone (`--features standalone`).

pub mod domain;
pub mod error;
pub mod platform;

#[cfg(feature = "cli")]
pub mod cli;

#[cfg(feature = "tui")]
pub mod tui;

#[cfg(feature = "gui")]
pub mod gui;

use rusthub_core::ToolDescriptor;

/// Descritor oficial do PortGuard no registro do RustHub.
pub const DESCRIPTOR: ToolDescriptor = ToolDescriptor {
    id: "ports",
    display_name: "PortGuard",
    summary: "Inspeciona portas TCP/UDP ativas, PID, memoria RAM e encerra processos",
    version: env!("CARGO_PKG_VERSION"),
};
