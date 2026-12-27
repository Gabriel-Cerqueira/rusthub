//! # `rusthub-tui`
//!
//! Camada compartilhada de terminal e componentes `ratatui` do **RustHub**.
//! Fornece `TerminalSession` (RAII + panic hook), tema visual unificado, helpers de layout,
//! mensagens de status temporarias e a trait `TuiTool` usada pelo Hub interativo.

pub mod layout;
pub mod status;
pub mod terminal;
pub mod theme;
pub mod tool;
pub mod widgets;

pub use layout::centered_rect;
pub use status::StatusToast;
pub use terminal::TerminalSession;
pub use theme::Theme;
pub use tool::{ToolAction, TuiTool};
