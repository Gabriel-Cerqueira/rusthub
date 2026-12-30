//! Funções puras de filtragem, ordenação e estatísticas para a GUI do TempGuard.

use crate::domain::{EntryStatus, TempEntry};
use std::collections::HashSet;
use std::path::PathBuf;

/// Campo usado na ordenação da lista de itens do TempGuard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempSortField {
    Size,
    Name,
    Age,
    Category,
}

/// Direção da ordenação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempSortDirection {
    Ascending,
    Descending,
}

/// Estatísticas agregadas sobre os itens filtrados e selecionados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TempGuardStats {
    pub visible_count: usize,
    pub cleanable_count: usize,
    pub selected_count: usize,
    pub selected_bytes: u64,
}

/// Filtra e ordena `entries` retornando os índices visíveis em `entries`.
pub fn filter_and_sort_entries(
    entries: &[TempEntry],
    query: &str,
    sort_field: TempSortField,
    sort_direction: TempSortDirection,
) -> Vec<usize> {
    let normalized = query.trim().to_lowercase();

    let mut indices: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            if normalized.is_empty() {
                return true;
            }
            entry.name.to_lowercase().contains(&normalized)
                || entry
                    .path
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&normalized)
                || entry.category.label().to_lowercase().contains(&normalized)
        })
        .map(|(idx, _)| idx)
        .collect();

    indices.sort_by(|&a_idx, &b_idx| {
        let a = &entries[a_idx];
        let b = &entries[b_idx];

        let ord = match sort_field {
            TempSortField::Size => a.size_bytes.cmp(&b.size_bytes),
            TempSortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            TempSortField::Age => a.last_modified.cmp(&b.last_modified),
            TempSortField::Category => a.category.label().cmp(b.category.label()),
        };

        let ord = match sort_direction {
            TempSortDirection::Ascending => ord,
            TempSortDirection::Descending => ord.reverse(),
        };

        ord.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    indices
}

/// Calcula contadores sobre os itens visíveis e a seleção atual.
pub fn compute_stats(
    entries: &[TempEntry],
    filtered_indices: &[usize],
    selected_paths: &HashSet<PathBuf>,
) -> TempGuardStats {
    let mut stats = TempGuardStats {
        visible_count: filtered_indices.len(),
        ..TempGuardStats::default()
    };

    for &idx in filtered_indices {
        let Some(entry) = entries.get(idx) else {
            continue;
        };
        if entry.status == EntryStatus::Cleanable {
            stats.cleanable_count += 1;
            if selected_paths.contains(&entry.path) {
                stats.selected_count += 1;
                stats.selected_bytes += entry.size_bytes;
            }
        }
    }

    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TempCategory;
    use chrono::{Duration, Local};

    fn sample(
        name: &str,
        category: TempCategory,
        size: u64,
        days_ago: i64,
        status: EntryStatus,
    ) -> TempEntry {
        TempEntry {
            category,
            location_root: PathBuf::from(r"C:\Temp"),
            name: name.to_string(),
            path: PathBuf::from(format!(r"C:\Temp\{name}")),
            is_dir: false,
            size_bytes: size,
            file_count: 1,
            last_modified: Some(Local::now() - Duration::days(days_ago)),
            status,
        }
    }

    #[test]
    fn test_filter_and_sort_entries() {
        let entries = vec![
            sample(
                "b.tmp",
                TempCategory::UserTemp,
                200,
                1,
                EntryStatus::Cleanable,
            ),
            sample(
                "a.dmp",
                TempCategory::CrashDumps,
                900,
                10,
                EntryStatus::Cleanable,
            ),
            sample(
                "c.tmp",
                TempCategory::UserTemp,
                500,
                5,
                EntryStatus::ProtectedReparsePoint,
            ),
        ];

        assert_eq!(
            filter_and_sort_entries(
                &entries,
                "",
                TempSortField::Size,
                TempSortDirection::Descending
            ),
            vec![1, 2, 0]
        );
        assert_eq!(
            filter_and_sort_entries(
                &entries,
                "crash",
                TempSortField::Name,
                TempSortDirection::Ascending
            ),
            vec![1]
        );
        assert_eq!(
            filter_and_sort_entries(
                &entries,
                "",
                TempSortField::Name,
                TempSortDirection::Ascending
            ),
            vec![1, 0, 2]
        );
        assert_eq!(
            filter_and_sort_entries(
                &entries,
                "",
                TempSortField::Age,
                TempSortDirection::Ascending
            ),
            vec![1, 2, 0]
        );
    }

    #[test]
    fn test_compute_stats_ignores_non_cleanable() {
        let entries = vec![
            sample(
                "ok.tmp",
                TempCategory::UserTemp,
                1024,
                1,
                EntryStatus::Cleanable,
            ),
            sample(
                "link.tmp",
                TempCategory::UserTemp,
                4096,
                1,
                EntryStatus::ProtectedReparsePoint,
            ),
        ];
        let mut selected = HashSet::new();
        selected.insert(entries[0].path.clone());
        selected.insert(entries[1].path.clone());

        let stats = compute_stats(&entries, &[0, 1], &selected);
        assert_eq!(stats.visible_count, 2);
        assert_eq!(stats.cleanable_count, 1);
        assert_eq!(stats.selected_count, 1);
        assert_eq!(stats.selected_bytes, 1024);
    }
}
