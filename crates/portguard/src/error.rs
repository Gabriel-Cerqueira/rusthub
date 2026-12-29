//! Erros tipados de domínio e plataforma do PortGuard.

use thiserror::Error;

/// Erros recuperáveis produzidos durante a varredura ou encerramento de processos.
#[derive(Debug, Error)]
pub enum PortGuardError {
    #[error("Falha na API Win32 `{api}` (codigo {code})")]
    Win32Api { api: &'static str, code: u32 },

    #[error("Nao e permitido encerrar o System Idle Process (PID 0)")]
    SystemIdleProtected,

    #[error("Processo com PID {0} nao encontrado")]
    ProcessNotFound(u32),

    #[error("Nenhum processo encontrado utilizando a porta {0}")]
    PortNotOccupied(u16),

    #[error("Falha ao encerrar o processo com PID {0}")]
    TerminationFailed(u32),

    #[error("O scanner nativo do PortGuard ainda nao e suportado nesta plataforma")]
    UnsupportedPlatform,

    #[error("Erro de entrada/saida: {0}")]
    Io(#[from] std::io::Error),
}
