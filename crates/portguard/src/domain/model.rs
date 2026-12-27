//! Estruturas fundamentais para portas de rede e processos do sistema operacional.

use crate::domain::tags::infer_dev_tag;
use rusthub_core::format::format_bytes;
use serde::Serialize;
use std::fmt;

/// Protocolo da camada de transporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum Protocol {
    Tcp,
    Udp,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Protocol::Tcp => write!(f, "TCP"),
            Protocol::Udp => write!(f, "UDP"),
        }
    }
}

/// Estado de conexao TCP/UDP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PortState {
    Listening,
    Established,
    TimeWait,
    CloseWait,
    Other(String),
}

impl fmt::Display for PortState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortState::Listening => write!(f, "LISTENING"),
            PortState::Established => write!(f, "ESTABLISHED"),
            PortState::TimeWait => write!(f, "TIME_WAIT"),
            PortState::CloseWait => write!(f, "CLOSE_WAIT"),
            PortState::Other(s) => write!(f, "{s}"),
        }
    }
}

/// Metadados de um processo coletados do sistema operacional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub exe_path: Option<String>,
    pub memory_bytes: u64,
    pub cmd_args: Vec<String>,
}

impl ProcessInfo {
    /// Formata o consumo de memoria reutilizando `rusthub_core::format::format_bytes`.
    pub fn formatted_memory(&self) -> String {
        format_bytes(self.memory_bytes)
    }
}

/// Entrada representando uma porta ativa e seu processo proprietario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PortEntry {
    pub port: u16,
    pub protocol: Protocol,
    pub state: PortState,
    pub local_ip: String,
    pub pid: u32,
    pub process: Option<ProcessInfo>,
    pub dev_tag: Option<&'static str>,
}

impl PortEntry {
    pub fn new(
        port: u16,
        protocol: Protocol,
        state: PortState,
        local_ip: String,
        pid: u32,
        process: Option<ProcessInfo>,
    ) -> Self {
        let dev_tag = infer_dev_tag(port, process.as_ref().map(|p| p.name.as_str()));

        Self {
            port,
            protocol,
            state,
            local_ip,
            pid,
            process,
            dev_tag,
        }
    }

    /// Atualiza a tag de desenvolvimento apos enriquecer o processo associado.
    pub fn refresh_dev_tag(&mut self) {
        self.dev_tag = infer_dev_tag(self.port, self.process.as_ref().map(|p| p.name.as_str()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_formatting() {
        let proc = ProcessInfo {
            pid: 1234,
            name: "test.exe".to_string(),
            exe_path: None,
            memory_bytes: 142 * 1024 * 1024 + 512 * 1024,
            cmd_args: vec![],
        };
        assert_eq!(proc.formatted_memory(), "142.5 MB");

        let small_proc = ProcessInfo {
            pid: 5678,
            name: "tiny.exe".to_string(),
            exe_path: None,
            memory_bytes: 512 * 1024,
            cmd_args: vec![],
        };
        assert_eq!(small_proc.formatted_memory(), "512.0 KB");
    }
}
