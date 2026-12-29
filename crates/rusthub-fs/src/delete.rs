//! Exclusão segura de arquivos e pastas, classificando itens em uso ou sem permissão.

use crate::reparse::is_reparse_point;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Estratégia de remoção no sistema de arquivos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMethod {
    /// Remove diretamente do disco (`remove_file` / `remove_dir_all`).
    Permanent,
    /// Move para a Lixeira do sistema operacional.
    Trash,
}

/// Erro classificado durante a exclusao de um item.
#[derive(Debug, Error)]
pub enum DeleteError {
    #[error("Caminho nao encontrado: {0}")]
    NotFound(PathBuf),

    #[error("Item protegido (reparse point): {0}")]
    ReparsePoint(PathBuf),

    #[error("Arquivo ou pasta em uso por outro processo: {0}")]
    InUse(String),

    #[error("Permissao negada: {0}")]
    PermissionDenied(String),

    #[error("Falha ao excluir '{path}': {message}")]
    Other { path: PathBuf, message: String },
}

/// Remove um arquivo ou diretório, bloqueando reparse points e classificando arquivos travados.
pub fn delete_entry(path: &Path, method: DeleteMethod) -> Result<(), DeleteError> {
    let meta = fs::symlink_metadata(path).map_err(|e| classify_io_error(path, &e))?;

    if is_reparse_point(path) {
        return Err(DeleteError::ReparsePoint(path.to_path_buf()));
    }

    match method {
        DeleteMethod::Trash => trash::delete(path).map_err(|e| DeleteError::Other {
            path: path.to_path_buf(),
            message: format!("Trash operation failed: {e}"),
        }),
        DeleteMethod::Permanent => {
            let res = if meta.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            };
            res.map_err(|e| classify_io_error(path, &e))
        }
    }
}

fn classify_io_error(path: &Path, err: &std::io::Error) -> DeleteError {
    if err.kind() == ErrorKind::NotFound {
        return DeleteError::NotFound(path.to_path_buf());
    }

    // Windows ERROR_SHARING_VIOLATION (32) e ERROR_LOCK_VIOLATION (33)
    if matches!(err.raw_os_error(), Some(32) | Some(33)) {
        return DeleteError::InUse(format!("{}: {err}", path.display()));
    }

    if err.kind() == ErrorKind::PermissionDenied {
        return DeleteError::PermissionDenied(format!("{}: {err}", path.display()));
    }

    DeleteError::Other {
        path: path.to_path_buf(),
        message: err.to_string(),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use tempfile::tempdir;

    #[test]
    fn test_locked_file_returns_in_use_and_is_preserved() {
        let dir = tempdir().unwrap();
        let locked_path = dir.path().join("travado.tmp");

        let _handle = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .share_mode(0)
            .open(&locked_path)
            .unwrap();

        let err = delete_entry(&locked_path, DeleteMethod::Permanent).unwrap_err();
        assert!(
            matches!(err, DeleteError::InUse(_)),
            "esperado DeleteError::InUse, obtido: {err:?}"
        );
        assert!(locked_path.exists());
    }
}
