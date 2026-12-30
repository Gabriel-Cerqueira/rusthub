//! Funções puras de filtragem, ordenação e estatísticas para a GUI do DevSweep.

use crate::scanner::model::{Ecosystem, ProjectInfo, SortDirection, SortField};
use std::collections::HashSet;

/// Catálogo ordenado dos 9 ecossistemas suportados pelo DevSweep.
pub const ALL_ECOSYSTEMS: &[Ecosystem] = &[
    Ecosystem::Rust,
    Ecosystem::Node,
    Ecosystem::Python,
    Ecosystem::GradleJava,
    Ecosystem::DotNet,
    Ecosystem::CppCmake,
    Ecosystem::FlutterDart,
    Ecosystem::Elixir,
    Ecosystem::PhpComposer,
];

/// Filtra e ordena os projetos retornando os índices visíveis em `projects`.
pub fn filter_and_sort_projects(
    projects: &[ProjectInfo],
    query: &str,
    ecosystem_filter: Option<Ecosystem>,
    sort_field: SortField,
    sort_direction: SortDirection,
) -> Vec<usize> {
    let normalized = query.trim().to_lowercase();

    let mut indices: Vec<usize> = projects
        .iter()
        .enumerate()
        .filter(|(_, project)| {
            if let Some(eco) = ecosystem_filter
                && project.ecosystem != eco
            {
                return false;
            }

            if normalized.is_empty() {
                return true;
            }

            project.name.to_lowercase().contains(&normalized)
                || project
                    .root_path
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&normalized)
                || project
                    .ecosystem
                    .as_str()
                    .to_lowercase()
                    .contains(&normalized)
                || project
                    .artifacts
                    .iter()
                    .any(|a| a.name.to_lowercase().contains(&normalized))
        })
        .map(|(idx, _)| idx)
        .collect();

    indices.sort_by(|&a_idx, &b_idx| {
        let a = &projects[a_idx];
        let b = &projects[b_idx];

        let ord = match sort_field {
            SortField::Size => a.total_size_bytes.cmp(&b.total_size_bytes),
            SortField::Age => a.last_modified.cmp(&b.last_modified),
            SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortField::Ecosystem => a.ecosystem.as_str().cmp(b.ecosystem.as_str()),
        };

        match sort_direction {
            SortDirection::Ascending => ord,
            SortDirection::Descending => ord.reverse(),
        }
    });

    indices
}

/// Retorna `(quantidade_selecionada, total_bytes_selecionados)`.
pub fn selected_stats(projects: &[ProjectInfo], selected_ids: &HashSet<String>) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;

    for project in projects {
        if selected_ids.contains(&project.id) {
            count += 1;
            bytes += project.total_size_bytes;
        }
    }

    (count, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::model::ArtifactFolder;
    use chrono::{Duration, Local};
    use std::path::PathBuf;

    fn sample_project(name: &str, eco: Ecosystem, size: u64, days_ago: i64) -> ProjectInfo {
        let modified = Local::now() - Duration::days(days_ago);
        ProjectInfo::new(
            name.to_string(),
            PathBuf::from(format!(r"C:\projetos\{name}")),
            eco,
            vec![ArtifactFolder {
                name: "target".to_string(),
                full_path: PathBuf::from(format!(r"C:\projetos\{name}\target")),
                size_bytes: size,
                file_count: 10,
                last_modified: Some(modified),
            }],
        )
    }

    #[test]
    fn test_filter_and_sort_projects() {
        let projects = vec![
            sample_project("beta", Ecosystem::Rust, 500, 1),
            sample_project("alpha", Ecosystem::Node, 200, 10),
            sample_project("gamma", Ecosystem::Rust, 800, 5),
        ];

        let by_size_desc = filter_and_sort_projects(
            &projects,
            "",
            None,
            SortField::Size,
            SortDirection::Descending,
        );
        assert_eq!(by_size_desc, vec![2, 0, 1]);

        let only_rust = filter_and_sort_projects(
            &projects,
            "",
            Some(Ecosystem::Rust),
            SortField::Name,
            SortDirection::Ascending,
        );
        assert_eq!(only_rust, vec![0, 2]);

        let by_query = filter_and_sort_projects(
            &projects,
            "node",
            None,
            SortField::Size,
            SortDirection::Descending,
        );
        assert_eq!(by_query, vec![1]);

        let by_age_asc = filter_and_sort_projects(
            &projects,
            "",
            None,
            SortField::Age,
            SortDirection::Ascending,
        );
        assert_eq!(by_age_asc, vec![1, 2, 0]);
    }

    #[test]
    fn test_selected_stats() {
        let projects = vec![
            sample_project("a", Ecosystem::Rust, 1024, 1),
            sample_project("b", Ecosystem::Node, 2048, 2),
        ];
        let mut selected = HashSet::new();
        selected.insert(projects[0].id.clone());

        assert_eq!(selected_stats(&projects, &selected), (1, 1024));
    }
}
