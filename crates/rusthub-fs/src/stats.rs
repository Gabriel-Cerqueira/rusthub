//! Calculo paralelo de tamanho, contagem de arquivos e data de modificacao mais recente.

use crate::reparse::is_reparse_point;
use chrono::{DateTime, Local};
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// Estatisticas agregadas de uma pasta ou arquivo.
#[derive(Debug, Clone, Default)]
pub struct FolderStats {
    pub size_bytes: u64,
    pub file_count: usize,
    pub latest_modified: Option<DateTime<Local>>,
}

/// Calcula tamanho total, quantidade de arquivos e timestamp mais recente sem seguir links.
pub fn folder_stats(path: &Path) -> FolderStats {
    let mut stats = FolderStats::default();
    let mut latest_sys_time: Option<SystemTime> = None;

    if is_reparse_point(path) {
        return stats;
    }

    let walker = jwalk::WalkDir::new(path)
        .skip_hidden(false)
        .follow_links(false);

    for entry_result in walker {
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => continue,
        };

        if entry.file_type().is_symlink() || is_reparse_point(&entry.path()) {
            continue;
        }

        if let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            stats.size_bytes += meta.len();
            stats.file_count += 1;

            if let Ok(mod_time) = meta.modified() {
                match latest_sys_time {
                    Some(prev) if mod_time > prev => {
                        latest_sys_time = Some(mod_time);
                    }
                    None => {
                        latest_sys_time = Some(mod_time);
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some(sys_time) = latest_sys_time {
        stats.latest_modified = Some(sys_time.into());
    } else if let Ok(meta) = fs::symlink_metadata(path)
        && let Ok(mod_time) = meta.modified()
    {
        stats.latest_modified = Some(mod_time.into());
    }

    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_folder_stats_counts_files_and_bytes() {
        let dir = tempdir().unwrap();
        let mut f1 = fs::File::create(dir.path().join("a.bin")).unwrap();
        f1.write_all(b"12345").unwrap();
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).unwrap();
        let mut f2 = fs::File::create(sub.join("b.bin")).unwrap();
        f2.write_all(b"678901").unwrap();

        let stats = folder_stats(dir.path());
        assert_eq!(stats.file_count, 2);
        assert_eq!(stats.size_bytes, 11);
        assert!(stats.latest_modified.is_some());
    }
}
