//! Validação de fronteira de caminho para impedir exclusões fora da raiz autorizada.

use crate::reparse::is_reparse_point;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Erros de segurança ao validar um caminho candidato a operações destrutivas.
#[derive(Debug, Error)]
pub enum PathGuardError {
    #[error("Caminho nao encontrado: {0}")]
    NotFound(PathBuf),

    #[error("Violacao de seguranca: '{candidate}' esta fora da raiz '{root}'")]
    OutsideRoot { candidate: PathBuf, root: PathBuf },

    #[error("Violacao de seguranca: nao e permitido operar sobre a propria raiz '{0}'")]
    EqualsRoot(PathBuf),

    #[error("Item protegido: '{0}' e um reparse point (symlink, junction ou socket)")]
    ReparsePoint(PathBuf),
}

/// Garante que caminhos candidatos estejam estritamente contidos em uma raiz autorizada.
#[derive(Debug, Clone)]
pub struct PathGuard {
    root: PathBuf,
}

impl PathGuard {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Valida que `candidate` existe, não é reparse point e está estritamente dentro da raiz.
    pub fn validate_child(&self, candidate: &Path) -> Result<(), PathGuardError> {
        if std::fs::symlink_metadata(candidate).is_err() {
            return Err(PathGuardError::NotFound(candidate.to_path_buf()));
        }

        if is_reparse_point(candidate) {
            return Err(PathGuardError::ReparsePoint(candidate.to_path_buf()));
        }

        if !candidate.starts_with(&self.root) {
            return Err(PathGuardError::OutsideRoot {
                candidate: candidate.to_path_buf(),
                root: self.root.clone(),
            });
        }

        if candidate == self.root {
            return Err(PathGuardError::EqualsRoot(candidate.to_path_buf()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_path_guard_blocks_root_and_outside() {
        let dir = tempdir().unwrap();
        let other = tempdir().unwrap();
        let child = dir.path().join("ok");
        std::fs::create_dir(&child).unwrap();

        let guard = PathGuard::new(dir.path().to_path_buf());
        assert!(guard.validate_child(&child).is_ok());
        assert!(matches!(
            guard.validate_child(dir.path()),
            Err(PathGuardError::EqualsRoot(_))
        ));
        assert!(matches!(
            guard.validate_child(other.path()),
            Err(PathGuardError::OutsideRoot { .. })
        ));
    }
}
