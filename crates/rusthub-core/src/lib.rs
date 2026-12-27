//! # `rusthub-core`
//!
//! Camada de fundacao agnostica de interface grafica do **RustHub**.
//! Contem descritores de ferramentas, formatadores compartilhados e helpers de prompt CLI.
//! Por regra arquitetural, esta crate nunca deve depender de `ratatui` ou `crossterm`.

pub mod descriptor;
pub mod format;
pub mod prompt;

pub use descriptor::{OutputFormat, ToolDescriptor};
pub use format::{format_age, format_bytes};
pub use prompt::confirm_prompt;
