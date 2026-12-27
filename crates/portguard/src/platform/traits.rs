//! Contratos de abstracao do sistema operacional para descoberta de portas e processos.

use crate::domain::{PortEntry, PortState};
use crate::error::PortGuardError;

/// Contrato para varredura de portas ativas no host.
pub trait PortScanner: Send {
    /// Retorna todas as portas TCP e UDP ativas no sistema.
    fn scan_all(&self) -> Result<Vec<PortEntry>, PortGuardError>;

    /// Retorna apenas portas em estado de escuta (`LISTENING`).
    fn scan_listening(&self) -> Result<Vec<PortEntry>, PortGuardError> {
        Ok(self
            .scan_all()?
            .into_iter()
            .filter(|entry| entry.state == PortState::Listening)
            .collect())
    }
}

/// Contrato para inspecao e encerramento de processos.
pub trait ProcessController: Send {
    /// Atualiza o snapshot interno e enriquece as entradas de porta com metadados de processo.
    fn enrich_ports(&mut self, ports: &mut [PortEntry]);

    /// Encerra o processo identificado por `pid`.
    fn kill_process(&self, pid: u32) -> Result<(), PortGuardError>;
}
