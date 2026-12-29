//! # `rusthub-fs`
//!
//! Operações seguras de sistema de arquivos compartilhadas entre ferramentas do **RustHub**
//! (como `devsweep` e o futuro `tempguard`). Implementada 100% em Rust seguro (`unsafe_code = "deny"`).

pub mod delete;
pub mod guard;
pub mod reparse;
pub mod stats;

pub use delete::{DeleteError, DeleteMethod, delete_entry};
pub use guard::{PathGuard, PathGuardError};
pub use reparse::is_reparse_point;
pub use stats::{FolderStats, folder_stats};
