//! Detecção segura de symlinks, junctions e sockets (reparse points no Windows).

use std::fs;
use std::path::Path;

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

/// Retorna `true` se o caminho for um symlink, junction ou reparse point (ex.: socket AF_UNIX).
///
/// Usa `symlink_metadata` para inspecionar o próprio item sem seguir o destino.
pub fn is_reparse_point(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };

    if meta.file_type().is_symlink() {
        return true;
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }

    false
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::process::Command;
    use tempfile::tempdir;

    #[test]
    fn test_detects_windows_junction_as_reparse_point() {
        let base = tempdir().unwrap();
        let target = base.path().join("alvo");
        let link = base.path().join("atalho");
        fs::create_dir(&target).unwrap();

        let status = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &link.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .status()
            .unwrap();
        assert!(status.success());

        assert!(!is_reparse_point(&target));
        assert!(is_reparse_point(&link));
    }
}
