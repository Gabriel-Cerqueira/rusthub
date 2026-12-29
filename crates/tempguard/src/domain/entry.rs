//! Representação de um item temporário de primeiro nível descoberto na varredura.

use crate::domain::TempCategory;
use chrono::{DateTime, Local};
use serde::Serialize;
use std::path::PathBuf;

/// Situação de segurança/disponibilidade de um item para exclusão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntryStatus {
    /// Pode ser excluído respeitando o filtro de idade.
    Cleanable,
    /// Reparse point (symlink, junction ou socket): protegido e nunca excluído.
    ProtectedReparsePoint,
    /// Arquivo travado ou em uso por outro processo durante exclusão anterior.
    InUse,
    /// Acesso negado pelo sistema operacional.
    PermissionDenied,
}

/// Item de primeiro nível (arquivo ou subpasta) dentro de um `TempLocation`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TempEntry {
    pub category: TempCategory,
    pub location_root: PathBuf,
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub file_count: usize,
    pub last_modified: Option<DateTime<Local>>,
    pub status: EntryStatus,
}
