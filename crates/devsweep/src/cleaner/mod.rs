//! # Motor de Limpeza Segura de Artefatos
//!
//! Implementa validacao defensiva e exclusao segura (Lixeira por padrao) de pastas de build.

use crate::error::SafetyError;
use crate::scanner::model::{ArtifactFolder, ProjectInfo};
use crate::scanner::rules::is_known_artifact_name;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

/// Metodo escolhido para a exclusao dos arquivos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletionMethod {
    /// Move os arquivos para a Lixeira do sistema operacional (permite restauracao).
    Trash,
    /// Remove os arquivos definitivamente do disco usando `std::fs::remove_dir_all`.
    Permanent,
}

/// Resultado detalhado de uma operacao de limpeza de artefato individual.
#[derive(Debug, Clone)]
pub struct CleanResult {
    pub artifact_path: PathBuf,
    pub bytes_freed: u64,
    pub success: bool,
    pub error: Option<String>,
}

/// Mensagens assincronas emitidas durante a exclusao em segundo plano.
#[derive(Debug, Clone)]
pub enum CleanMessage {
    CleaningArtifact {
        project_id: String,
        project_name: String,
        artifact_name: String,
        current_step: usize,
        total_steps: usize,
    },
    ArtifactCleaned {
        project_id: String,
        result: CleanResult,
    },
    Finished {
        total_freed: u64,
        deleted_count: usize,
        failed_count: usize,
    },
}

/// Validador tipado de seguranca contra exclusoes acidentais.
pub fn validate_artifact_safety(
    project_root: &Path,
    artifact_path: &Path,
) -> Result<(), SafetyError> {
    if !artifact_path.exists() {
        return Err(SafetyError::NotFound(artifact_path.to_path_buf()));
    }

    if !artifact_path.starts_with(project_root) {
        return Err(SafetyError::OutsideProjectRoot {
            artifact: artifact_path.to_path_buf(),
            root: project_root.to_path_buf(),
        });
    }

    if artifact_path == project_root {
        return Err(SafetyError::CannotDeleteRoot(artifact_path.to_path_buf()));
    }

    let folder_name = artifact_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| SafetyError::InvalidFolderName(artifact_path.to_path_buf()))?;

    if !is_known_artifact_name(folder_name) {
        return Err(SafetyError::UnknownArtifact(folder_name.to_string()));
    }

    Ok(())
}

/// Executa a limpeza de um artefato individual aplicando as validacoes de seguranca.
pub fn clean_artifact(
    project_root: &Path,
    artifact: &ArtifactFolder,
    method: DeletionMethod,
) -> CleanResult {
    let mut result = CleanResult {
        artifact_path: artifact.full_path.clone(),
        bytes_freed: 0,
        success: false,
        error: None,
    };

    if let Err(err) = validate_artifact_safety(project_root, &artifact.full_path) {
        result.error = Some(err.to_string());
        return result;
    }

    let delete_op = match method {
        DeletionMethod::Trash => {
            trash::delete(&artifact.full_path).map_err(|e| format!("Trash operation failed: {e}"))
        }
        DeletionMethod::Permanent => fs::remove_dir_all(&artifact.full_path)
            .map_err(|e| format!("Permanent deletion failed: {e}")),
    };

    match delete_op {
        Ok(()) => {
            result.bytes_freed = artifact.size_bytes;
            result.success = true;
        }
        Err(err) => {
            result.error = Some(err);
        }
    }

    result
}

/// Executa a limpeza de todos os artefatos vinculados a um projeto de forma sincrona.
pub fn clean_project(project: &ProjectInfo, method: DeletionMethod) -> Vec<CleanResult> {
    project
        .artifacts
        .iter()
        .map(|artifact| clean_artifact(&project.root_path, artifact, method))
        .collect()
}

/// Executa a limpeza em lote em uma thread de background enviando progresso em tempo real.
pub fn clean_projects_threaded(
    projects_to_clean: Vec<ProjectInfo>,
    method: DeletionMethod,
    sender: Sender<CleanMessage>,
) {
    let total_steps: usize = projects_to_clean.iter().map(|p| p.artifacts.len()).sum();
    let mut current_step = 0;
    let mut total_freed = 0u64;
    let mut deleted_count = 0usize;
    let mut failed_count = 0usize;

    for project in projects_to_clean {
        let mut proj_has_failure = false;

        for artifact in &project.artifacts {
            current_step += 1;

            let _ = sender.send(CleanMessage::CleaningArtifact {
                project_id: project.id.clone(),
                project_name: project.name.clone(),
                artifact_name: artifact.name.clone(),
                current_step,
                total_steps,
            });

            let res = clean_artifact(&project.root_path, artifact, method);

            if res.success {
                total_freed += res.bytes_freed;
            } else {
                proj_has_failure = true;
            }

            let _ = sender.send(CleanMessage::ArtifactCleaned {
                project_id: project.id.clone(),
                result: res,
            });
        }

        if !proj_has_failure {
            deleted_count += 1;
        } else {
            failed_count += 1;
        }
    }

    let _ = sender.send(CleanMessage::Finished {
        total_freed,
        deleted_count,
        failed_count,
    });
}
