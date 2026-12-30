//! Motor de limpeza segura de itens temporários com validação dupla (`validate_root` + `PathGuard`).

use crate::domain::{EntryStatus, TempCategory, TempEntry};
use crate::guard::validate_root;
use rusthub_fs::{DeleteError, DeleteMethod, PathGuard, delete_entry};
use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Desfecho individual da tentativa de exclusão de um item temporário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TempCleanOutcome {
    Deleted,
    SkippedProtected,
    InUse,
    PermissionDenied,
    Failed(String),
}

/// Resultado detalhado do processamento de um `TempEntry`.
#[derive(Debug, Clone)]
pub struct TempCleanResult {
    pub path: PathBuf,
    pub category: TempCategory,
    pub bytes_freed: u64,
    pub outcome: TempCleanOutcome,
}

/// Mensagens assíncronas emitidas durante a limpeza em segundo plano.
#[derive(Debug, Clone)]
pub enum TempCleanMessage {
    CleaningEntry {
        name: String,
        current_step: usize,
        total_steps: usize,
    },
    EntryProcessed(TempCleanResult),
    Finished {
        total_freed: u64,
        deleted_count: usize,
        skipped_in_use: usize,
        failed_count: usize,
    },
}

/// Remove em lote as entradas selecionadas aplicando validação de raiz, fronteira e reparse points.
pub fn clean_entries(
    entries: Vec<TempEntry>,
    method: DeleteMethod,
    sender: Sender<TempCleanMessage>,
) {
    let total_steps = entries.len();
    let mut total_freed = 0u64;
    let mut deleted_count = 0usize;
    let mut skipped_in_use = 0usize;
    let mut failed_count = 0usize;

    for (idx, entry) in entries.into_iter().enumerate() {
        let _ = sender.send(TempCleanMessage::CleaningEntry {
            name: entry.name.clone(),
            current_step: idx + 1,
            total_steps,
        });

        let result = clean_single_entry(&entry, method);
        match &result.outcome {
            TempCleanOutcome::Deleted => {
                total_freed += result.bytes_freed;
                deleted_count += 1;
            }
            TempCleanOutcome::InUse => {
                skipped_in_use += 1;
            }
            TempCleanOutcome::SkippedProtected => {}
            TempCleanOutcome::PermissionDenied | TempCleanOutcome::Failed(_) => {
                failed_count += 1;
            }
        }

        let _ = sender.send(TempCleanMessage::EntryProcessed(result));
    }

    let _ = sender.send(TempCleanMessage::Finished {
        total_freed,
        deleted_count,
        skipped_in_use,
        failed_count,
    });
}

fn clean_single_entry(entry: &TempEntry, method: DeleteMethod) -> TempCleanResult {
    if entry.status != EntryStatus::Cleanable {
        return TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::SkippedProtected,
        };
    }

    if let Err(err) = validate_root(&entry.location_root) {
        return TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::Failed(err.to_string()),
        };
    }

    let guard = PathGuard::new(entry.location_root.clone());
    if let Err(err) = guard.validate_child(&entry.path) {
        let outcome = match err {
            rusthub_fs::PathGuardError::ReparsePoint(_)
            | rusthub_fs::PathGuardError::OutsideRoot { .. }
            | rusthub_fs::PathGuardError::EqualsRoot(_) => TempCleanOutcome::SkippedProtected,
            other => TempCleanOutcome::Failed(other.to_string()),
        };
        return TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome,
        };
    }

    match delete_entry(&entry.path, method) {
        Ok(()) => TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: entry.size_bytes,
            outcome: TempCleanOutcome::Deleted,
        },
        Err(DeleteError::InUse(_)) => TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::InUse,
        },
        Err(DeleteError::PermissionDenied(_)) => TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::PermissionDenied,
        },
        Err(DeleteError::ReparsePoint(_)) => TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::SkippedProtected,
        },
        Err(err) => TempCleanResult {
            path: entry.path.clone(),
            category: entry.category,
            bytes_freed: 0,
            outcome: TempCleanOutcome::Failed(err.to_string()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::mpsc::channel;
    use tempfile::tempdir;

    #[test]
    fn test_clean_entries_deletes_valid_and_protects_outside_and_reparse() {
        let root = tempdir().unwrap();
        let outside = tempdir().unwrap();

        let valid_file = root.path().join("cache.tmp");
        fs::write(&valid_file, b"12345").unwrap();

        let outside_file = outside.path().join("seguro.txt");
        fs::write(&outside_file, b"nao apagar").unwrap();

        let protected_file = root.path().join("link.tmp");
        fs::write(&protected_file, b"preservar").unwrap();

        let entries = vec![
            TempEntry {
                category: TempCategory::UserTemp,
                location_root: root.path().into(),
                name: "cache.tmp".into(),
                path: valid_file.clone(),
                is_dir: false,
                size_bytes: 5,
                file_count: 1,
                last_modified: None,
                status: EntryStatus::Cleanable,
            },
            TempEntry {
                category: TempCategory::UserTemp,
                location_root: root.path().into(),
                name: "seguro.txt".into(),
                path: outside_file.clone(),
                is_dir: false,
                size_bytes: 10,
                file_count: 1,
                last_modified: None,
                status: EntryStatus::Cleanable,
            },
            TempEntry {
                category: TempCategory::UserTemp,
                location_root: root.path().into(),
                name: "link.tmp".into(),
                path: protected_file.clone(),
                is_dir: false,
                size_bytes: 9,
                file_count: 1,
                last_modified: None,
                status: EntryStatus::ProtectedReparsePoint,
            },
        ];

        let (tx, rx) = channel();
        clean_entries(entries, DeleteMethod::Permanent, tx);

        assert!(!valid_file.exists());
        assert!(outside_file.exists());
        assert!(protected_file.exists());

        let finished = rx.try_iter().find_map(|m| match m {
            TempCleanMessage::Finished {
                total_freed,
                deleted_count,
                skipped_in_use,
                failed_count,
            } => Some((total_freed, deleted_count, skipped_in_use, failed_count)),
            _ => None,
        });
        assert_eq!(finished, Some((5, 1, 0, 0)));
    }
}
