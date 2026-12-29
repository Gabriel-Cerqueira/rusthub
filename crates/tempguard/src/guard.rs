//! Validação rigorosa de raízes para impedir varredura ou exclusão de pastas críticas.

use rusthub_fs::is_reparse_point;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

/// Motivos pelos quais uma raiz candidata pode ser rejeitada antes da varredura.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RootGuardError {
    #[error("Caminho vazio não é permitido como raiz")]
    EmptyPath,

    #[error("Caminho relativo '{0}' não é permitido como raiz")]
    RelativePath(PathBuf),

    #[error("Raiz de disco '{0}' é protegida contra varredura")]
    DriveRoot(PathBuf),

    #[error("Diretório crítico do sistema '{0}' é protegido")]
    ProtectedSystemDir(PathBuf),

    #[error("Raiz do perfil do usuário '{0}' é protegida")]
    UserProfileRoot(PathBuf),

    #[error("Raiz '{0}' é um reparse point e não será seguida")]
    ReparsePointRoot(PathBuf),
}

/// Verifica se `root` é um caminho seguro para servir de base a uma categoria temporária.
///
/// Rejeita caminhos vazios, relativos, raízes de disco (`C:\`), pasta do perfil do usuário,
/// pastas críticas do sistema (`%SystemRoot%`, `Program Files`, `Users`) e reparse points.
pub fn validate_root(root: &Path) -> Result<(), RootGuardError> {
    let raw_str = root.to_string_lossy();
    if raw_str.trim().is_empty() {
        return Err(RootGuardError::EmptyPath);
    }

    if !root.is_absolute() {
        return Err(RootGuardError::RelativePath(root.to_path_buf()));
    }

    // Rejeita raiz pura como `C:\` ou `/`
    let has_normal_component = root.components().any(|c| matches!(c, Component::Normal(_)));
    if !has_normal_component || root.parent().is_none() {
        return Err(RootGuardError::DriveRoot(root.to_path_buf()));
    }

    let normalized = normalize_for_compare(root);

    // Rejeita pasta raiz do perfil do usuário (ex.: `C:\Users\Usuario`)
    for env_key in ["USERPROFILE", "HOME"] {
        if let Ok(profile) = std::env::var(env_key)
            && !profile.trim().is_empty()
            && normalized == normalize_for_compare(Path::new(&profile))
        {
            return Err(RootGuardError::UserProfileRoot(root.to_path_buf()));
        }
    }

    // Rejeita diretórios críticos do Windows (ex.: `C:\Windows`, `Program Files`)
    let mut protected = vec![
        normalize_for_compare(Path::new(r"C:\Windows")),
        normalize_for_compare(Path::new(r"C:\Users")),
        normalize_for_compare(Path::new(r"C:\Program Files")),
        normalize_for_compare(Path::new(r"C:\Program Files (x86)")),
        normalize_for_compare(Path::new(r"C:\ProgramData")),
    ];

    for env_key in [
        "SystemRoot",
        "WINDIR",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
        "LOCALAPPDATA",
        "APPDATA",
    ] {
        if let Ok(val) = std::env::var(env_key)
            && !val.trim().is_empty()
        {
            protected.push(normalize_for_compare(Path::new(&val)));
        }
    }

    if protected.iter().any(|p| p == &normalized) {
        return Err(RootGuardError::ProtectedSystemDir(root.to_path_buf()));
    }

    if is_reparse_point(root) {
        return Err(RootGuardError::ReparsePointRoot(root.to_path_buf()));
    }

    Ok(())
}

fn normalize_for_compare(path: &Path) -> String {
    let text = path.to_string_lossy().replace('/', "\\");
    text.trim_end_matches('\\').to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_validate_root_rejects_dangerous_paths() {
        assert_eq!(validate_root(Path::new("")), Err(RootGuardError::EmptyPath));
        assert!(matches!(
            validate_root(Path::new("relativo\\pasta")),
            Err(RootGuardError::RelativePath(_))
        ));
        assert!(matches!(
            validate_root(Path::new(r"C:\")),
            Err(RootGuardError::DriveRoot(_))
        ));
        assert!(matches!(
            validate_root(Path::new(r"C:\Windows")),
            Err(RootGuardError::ProtectedSystemDir(_))
        ));
        assert!(matches!(
            validate_root(Path::new(r"C:\Program Files")),
            Err(RootGuardError::ProtectedSystemDir(_))
        ));

        if let Ok(profile) = std::env::var("USERPROFILE") {
            assert!(matches!(
                validate_root(Path::new(&profile)),
                Err(RootGuardError::UserProfileRoot(_))
            ));
        }

        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            assert!(matches!(
                validate_root(Path::new(&local_app_data)),
                Err(RootGuardError::ProtectedSystemDir(_))
            ));
        }
    }

    #[test]
    fn test_validate_root_accepts_safe_temp_directory() {
        let dir = tempdir().unwrap();
        assert!(validate_root(dir.path()).is_ok());
    }
}
