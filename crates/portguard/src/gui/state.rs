//! Funções puras de filtragem e métricas para a interface GUI do PortGuard.

use crate::domain::{PortEntry, PortState};

/// Métricas agregadas sobre as portas visíveis no filtro atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PortGuardMetrics {
    pub visible_count: usize,
    pub listening_count: usize,
    pub total_ram_bytes: u64,
}

/// Filtra `raw_ports` retornando os índices que combinam com a consulta textual.
///
/// Busca case-insensitive em porta, PID, protocolo, nome do processo e `dev_tag`.
pub fn filter_ports(raw_ports: &[PortEntry], query: &str) -> Vec<usize> {
    let normalized = query.trim().to_lowercase();

    raw_ports
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            if normalized.is_empty() {
                return true;
            }
            entry.port.to_string().contains(&normalized)
                || entry.pid.to_string().contains(&normalized)
                || entry
                    .dev_tag
                    .map(|tag| tag.to_lowercase().contains(&normalized))
                    .unwrap_or(false)
                || entry
                    .process
                    .as_ref()
                    .map(|proc_info| proc_info.name.to_lowercase().contains(&normalized))
                    .unwrap_or(false)
                || entry
                    .protocol
                    .to_string()
                    .to_lowercase()
                    .contains(&normalized)
        })
        .map(|(idx, _)| idx)
        .collect()
}

/// Calcula métricas agregadas apenas sobre os índices visíveis em `filtered_indices`.
pub fn compute_metrics(raw_ports: &[PortEntry], filtered_indices: &[usize]) -> PortGuardMetrics {
    let mut metrics = PortGuardMetrics::default();

    for &idx in filtered_indices {
        let Some(entry) = raw_ports.get(idx) else {
            continue;
        };
        metrics.visible_count += 1;
        if entry.state == PortState::Listening {
            metrics.listening_count += 1;
        }
        if let Some(proc_info) = &entry.process {
            metrics.total_ram_bytes += proc_info.memory_bytes;
        }
    }

    metrics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ProcessInfo, Protocol};

    fn sample(
        port: u16,
        proto: Protocol,
        state: PortState,
        pid: u32,
        name: &str,
        mb: u64,
    ) -> PortEntry {
        PortEntry::new(
            port,
            proto,
            state,
            "127.0.0.1".to_string(),
            pid,
            Some(ProcessInfo {
                pid,
                name: name.to_string(),
                exe_path: None,
                memory_bytes: mb * 1024 * 1024,
                cmd_args: vec![],
            }),
        )
    }

    #[test]
    fn test_filter_ports_by_query_fields() {
        let ports = vec![
            sample(
                3000,
                Protocol::Tcp,
                PortState::Listening,
                100,
                "node.exe",
                64,
            ),
            sample(
                5432,
                Protocol::Tcp,
                PortState::Listening,
                200,
                "postgres.exe",
                128,
            ),
            sample(
                5353,
                Protocol::Udp,
                PortState::Other("OPEN".into()),
                300,
                "svchost.exe",
                32,
            ),
        ];

        assert_eq!(filter_ports(&ports, ""), vec![0, 1, 2]);
        assert_eq!(filter_ports(&ports, "3000"), vec![0]);
        assert_eq!(filter_ports(&ports, "POST"), vec![1]);
        assert_eq!(filter_ports(&ports, "200"), vec![1]);
        assert_eq!(filter_ports(&ports, "udp"), vec![2]);
        assert_eq!(filter_ports(&ports, "inexistente"), Vec::<usize>::new());
    }

    #[test]
    fn test_compute_metrics() {
        let ports = vec![
            sample(
                3000,
                Protocol::Tcp,
                PortState::Listening,
                100,
                "node.exe",
                50,
            ),
            sample(
                8080,
                Protocol::Tcp,
                PortState::Established,
                101,
                "java.exe",
                150,
            ),
            sample(
                5432,
                Protocol::Tcp,
                PortState::Listening,
                200,
                "postgres.exe",
                100,
            ),
        ];

        let metrics = compute_metrics(&ports, &[0, 1, 2]);
        assert_eq!(metrics.visible_count, 3);
        assert_eq!(metrics.listening_count, 2);
        assert_eq!(metrics.total_ram_bytes, 300 * 1024 * 1024);

        let filtered = compute_metrics(&ports, &[0, 2]);
        assert_eq!(filtered.visible_count, 2);
        assert_eq!(filtered.listening_count, 2);
        assert_eq!(filtered.total_ram_bytes, 150 * 1024 * 1024);
    }
}
