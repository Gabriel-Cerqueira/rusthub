//! Infraestrutura compartilhada para a interface gráfica desktop (GPUI) do RustHub.

pub mod components;
pub mod theme;
pub mod tool;

pub use rusthub_core::ToolDescriptor;
pub use theme::{BadgeColors, RustHubPalette, palette};
pub use tool::{GuiToolEntry, ToolTone};
