//! Erros tipados de validação de raízes e operação do TempGuard.

use thiserror::Error;

/// Erros de alto nível do domínio TempGuard.
#[derive(Debug, Error)]
pub enum TempGuardError {
    #[error(transparent)]
    UnsafeRoot(#[from] crate::guard::RootGuardError),

    #[error(transparent)]
    Fs(#[from] rusthub_fs::DeleteError),

    #[error("Categoria desconhecida: '{0}'")]
    UnknownCategory(String),

    #[error("Erro de entrada/saída: {0}")]
    Io(#[from] std::io::Error),
}
