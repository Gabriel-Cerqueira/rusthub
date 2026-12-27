//! Erros tipados de seguranca e operacao do DevSweep.

use std::path::PathBuf;
use thiserror::Error;

/// Violacao detectada pelas checagens defensivas antes de excluir um artefato.
#[derive(Debug, Error)]
pub enum SafetyError {
    #[error("Diretorio do artefato nao existe: {0}")]
    NotFound(PathBuf),

    #[error("Violacao de seguranca: artefato '{artifact}' esta fora da raiz do projeto '{root}'")]
    OutsideProjectRoot { artifact: PathBuf, root: PathBuf },

    #[error("Violacao de seguranca: nao e permitido excluir a raiz do projeto '{0}'")]
    CannotDeleteRoot(PathBuf),

    #[error("Nome de pasta invalido para o caminho '{0}'")]
    InvalidFolderName(PathBuf),

    #[error("Violacao de seguranca: '{0}' nao e uma pasta de artefato de build reconhecida")]
    UnknownArtifact(String),
}

/// Erros de alto nivel do dominio DevSweep.
#[derive(Debug, Error)]
pub enum DevSweepError {
    #[error(transparent)]
    Safety(#[from] SafetyError),

    #[error("Falha ao mover para a lixeira: {0}")]
    Trash(String),

    #[error("Falha na exclusao permanente: {0}")]
    PermanentDelete(#[from] std::io::Error),
}
