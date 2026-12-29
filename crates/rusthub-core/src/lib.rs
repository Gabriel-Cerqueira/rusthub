//! # `rusthub-core`
//!
//! Camada base do **RustHub**, independente de interface gráfica.
//! Reúne descritores de ferramentas, formatadores de texto e prompts de confirmação CLI.
//! Por regra de arquitetura, esta crate nunca deve depender de `ratatui` ou `crossterm`.

pub mod descriptor;
pub mod format;
pub mod prompt;

pub use descriptor::{OutputFormat, ToolDescriptor};
pub use format::{format_age, format_bytes};
pub use prompt::confirm_prompt;
