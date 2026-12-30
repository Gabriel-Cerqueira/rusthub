//! Scanner seguro de primeiro nível para locais temporários e caches do TempGuard.

use crate::domain::{EntryStatus, LocationAccess, TempCategory, TempEntry, TempLocation};
use crate::guard::validate_root;
use rusthub_fs::{folder_stats, is_reparse_point};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Instant;

/// Mensagens assíncronas emitidas durante a varredura dos locais do TempGuard.
#[derive(Debug, Clone)]
pub enum TempScanMessage {
    Started {
        total_locations: usize,
    },
    ScanningLocation {
        category: TempCategory,
        label: String,
    },
    EntryFound(Box<TempEntry>),
    Finished {
        total_entries: usize,
        total_bytes: u64,
        elapsed_millis: u128,
    },
}

/// Varre os locais fornecidos respeitando `LocationAccess`, `validate_root` e cancelamento cooperativo.
pub fn scan_locations(
    locations: Vec<TempLocation>,
    sender: Sender<TempScanMessage>,
    cancel_flag: Arc<AtomicBool>,
) {
    let start_time = Instant::now();
    let _ = sender.send(TempScanMessage::Started {
        total_locations: locations.len(),
    });

    let mut total_entries = 0usize;
    let mut total_bytes = 0u64;

    for loc in locations {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }

        if loc.access != LocationAccess::Accessible {
            continue;
        }

        if validate_root(&loc.root).is_err() {
            continue;
        }

        let _ = sender.send(TempScanMessage::ScanningLocation {
            category: loc.category,
            label: loc.label.clone(),
        });

        let Ok(read_dir) = fs::read_dir(&loc.root) else {
            continue;
        };

        let prefix_lower = loc.name_prefix.as_deref().map(str::to_lowercase);

        for dir_entry_res in read_dir {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }

            let Ok(dir_entry) = dir_entry_res else {
                continue;
            };

            let name = dir_entry.file_name().to_string_lossy().to_string();
            if let Some(ref prefix) = prefix_lower
                && !name.to_lowercase().starts_with(prefix)
            {
                continue;
            }

            let path: PathBuf = dir_entry.path();
            if is_reparse_point(&path) {
                let entry = TempEntry {
                    category: loc.category,
                    location_root: loc.root.clone(),
                    name,
                    path,
                    is_dir: false,
                    size_bytes: 0,
                    file_count: 0,
                    last_modified: None,
                    status: EntryStatus::ProtectedReparsePoint,
                };
                total_entries += 1;
                let _ = sender.send(TempScanMessage::EntryFound(Box::new(entry)));
                continue;
            }

            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };

            let is_dir = meta.is_dir();
            let (size_bytes, file_count, last_modified) = if is_dir {
                let stats = folder_stats(&path);
                (stats.size_bytes, stats.file_count, stats.latest_modified)
            } else {
                let modified = meta.modified().ok().map(Into::into);
                (meta.len(), 1, modified)
            };

            let entry = TempEntry {
                category: loc.category,
                location_root: loc.root.clone(),
                name,
                path,
                is_dir,
                size_bytes,
                file_count,
                last_modified,
                status: EntryStatus::Cleanable,
            };

            total_entries += 1;
            total_bytes += size_bytes;
            let _ = sender.send(TempScanMessage::EntryFound(Box::new(entry)));
        }
    }

    let elapsed_millis = start_time.elapsed().as_millis();
    let _ = sender.send(TempScanMessage::Finished {
        total_entries,
        total_bytes,
        elapsed_millis,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::mpsc::channel;
    use tempfile::tempdir;

    #[test]
    fn test_scan_locations_respects_prefix_and_counts_bytes() {
        let dir = tempdir().unwrap();
        let mut f1 = fs::File::create(dir.path().join("thumbcache_32.db")).unwrap();
        f1.write_all(b"123456").unwrap();
        let mut f2 = fs::File::create(dir.path().join("outro.bin")).unwrap();
        f2.write_all(b"abcdef").unwrap();

        let sub = dir.path().join("thumbcache_dir");
        fs::create_dir(&sub).unwrap();
        let mut f3 = fs::File::create(sub.join("inner.dat")).unwrap();
        f3.write_all(b"1234").unwrap();

        let loc = TempLocation::new(TempCategory::Thumbnails, "Miniaturas", dir.path().into())
            .with_name_prefix("thumbcache_");

        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        scan_locations(vec![loc], tx, cancel);

        let msgs: Vec<_> = rx.try_iter().collect();
        let entries: Vec<_> = msgs
            .iter()
            .filter_map(|m| match m {
                TempScanMessage::EntryFound(e) => Some(e.as_ref()),
                _ => None,
            })
            .collect();

        assert_eq!(entries.len(), 2);
        assert!(entries.iter().all(|e| e.name.starts_with("thumbcache_")));
        assert_eq!(entries.iter().map(|e| e.size_bytes).sum::<u64>(), 10);

        let finished = msgs.iter().find_map(|m| match m {
            TempScanMessage::Finished {
                total_entries,
                total_bytes,
                ..
            } => Some((*total_entries, *total_bytes)),
            _ => None,
        });
        assert_eq!(finished, Some((2, 10)));
    }

    #[test]
    fn test_scan_locations_cooperative_cancel() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.tmp"), b"123").unwrap();
        let loc = TempLocation::new(TempCategory::UserTemp, "Temp", dir.path().into());

        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(true));
        scan_locations(vec![loc], tx, cancel);

        let entries_found = rx
            .try_iter()
            .filter(|m| matches!(m, TempScanMessage::EntryFound(_)))
            .count();
        assert_eq!(entries_found, 0);
    }
}
