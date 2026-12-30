//! Estado interativo da TUI do PortGuard com projeção por índices e backends injetáveis.

use crate::domain::PortEntry;
use crate::platform::{
    DefaultPortScanner, DefaultProcessController, PortScanner, ProcessController,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;
use rusthub_tui::{StatusToast, ToolAction};
use std::time::{Duration, Instant};

const AUTO_REFRESH_INTERVAL: Duration = Duration::from_secs(3);
const STATUS_TTL: Duration = Duration::from_secs(5);

/// Modos operacionais da interface interativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Normal,
    Filtering,
    ConfirmKill,
    Help,
}

/// Estado completo da interface PortGuard.
pub struct PortGuardApp {
    pub raw_ports: Vec<PortEntry>,
    /// Índices em `raw_ports` que satisfazem o filtro atual (evita clonar `PortEntry`).
    pub filtered_indices: Vec<usize>,
    pub selected_index: usize,
    pub table_state: TableState,
    pub filter_input: String,
    pub mode: AppMode,
    pub show_all_connections: bool,
    pub status: StatusToast,
    pub should_quit: bool,
    scanner: Box<dyn PortScanner>,
    controller: Box<dyn ProcessController>,
    last_auto_refresh: Instant,
}

impl Default for PortGuardApp {
    fn default() -> Self {
        Self::new()
    }
}

impl PortGuardApp {
    /// Inicializa o PortGuard usando os adaptadores reais do sistema operacional.
    pub fn new() -> Self {
        Self::with_backends(
            Box::new(DefaultPortScanner::default()),
            Box::new(DefaultProcessController::default()),
        )
    }

    /// Inicializa o PortGuard com backends customizados (ideal para testes unitários).
    pub fn with_backends(
        scanner: Box<dyn PortScanner>,
        controller: Box<dyn ProcessController>,
    ) -> Self {
        let mut app = Self {
            raw_ports: Vec::new(),
            filtered_indices: Vec::new(),
            selected_index: 0,
            table_state: TableState::default(),
            filter_input: String::new(),
            mode: AppMode::Normal,
            show_all_connections: false,
            status: StatusToast::with_message(
                "Pronto. Pressione '?' para ajuda ou 'Shift+K' para encerrar o processo.",
            ),
            should_quit: false,
            scanner,
            controller,
            last_auto_refresh: Instant::now(),
        };
        app.refresh_data_quiet();
        app
    }

    fn refresh_data_quiet(&mut self) {
        let mut ports = if self.show_all_connections {
            self.scanner.scan_all().unwrap_or_default()
        } else {
            self.scanner.scan_listening().unwrap_or_default()
        };

        self.controller.enrich_ports(&mut ports);
        self.raw_ports = ports;
        self.apply_filter();
        self.last_auto_refresh = Instant::now();
    }

    pub fn refresh_data(&mut self) {
        self.refresh_data_quiet();
        self.status.set("Portas atualizadas.");
    }

    pub fn maybe_auto_refresh(&mut self) {
        if self.mode == AppMode::Normal && self.last_auto_refresh.elapsed() >= AUTO_REFRESH_INTERVAL
        {
            self.refresh_data_quiet();
        }
    }

    pub fn toggle_listening_filter(&mut self) {
        self.show_all_connections = !self.show_all_connections;
        self.refresh_data();
    }

    pub fn apply_filter(&mut self) {
        let query = self.filter_input.trim().to_lowercase();

        self.filtered_indices = self
            .raw_ports
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                if query.is_empty() {
                    return true;
                }
                p.port.to_string().contains(&query)
                    || p.pid.to_string().contains(&query)
                    || p.dev_tag
                        .map(|t| t.to_lowercase().contains(&query))
                        .unwrap_or(false)
                    || p.process
                        .as_ref()
                        .map(|proc| proc.name.to_lowercase().contains(&query))
                        .unwrap_or(false)
                    || p.protocol.to_string().to_lowercase().contains(&query)
            })
            .map(|(idx, _)| idx)
            .collect();

        if self.filtered_indices.is_empty() {
            self.selected_index = 0;
            self.table_state.select(None);
        } else {
            if self.selected_index >= self.filtered_indices.len() {
                self.selected_index = self.filtered_indices.len() - 1;
            }
            self.table_state.select(Some(self.selected_index));
        }
    }

    pub fn filtered_ports(&self) -> impl Iterator<Item = &PortEntry> {
        self.filtered_indices
            .iter()
            .filter_map(|&idx| self.raw_ports.get(idx))
    }

    pub fn next_row(&mut self) {
        if !self.filtered_indices.is_empty() {
            if self.selected_index + 1 < self.filtered_indices.len() {
                self.selected_index += 1;
            } else {
                self.selected_index = 0;
            }
            self.table_state.select(Some(self.selected_index));
        }
    }

    pub fn previous_row(&mut self) {
        if !self.filtered_indices.is_empty() {
            if self.selected_index > 0 {
                self.selected_index -= 1;
            } else {
                self.selected_index = self.filtered_indices.len() - 1;
            }
            self.table_state.select(Some(self.selected_index));
        }
    }

    pub fn selected_port(&self) -> Option<&PortEntry> {
        self.filtered_indices
            .get(self.selected_index)
            .and_then(|&idx| self.raw_ports.get(idx))
    }

    pub fn get_active_status(&self) -> Option<&str> {
        self.status.active(STATUS_TTL)
    }

    pub fn kill_selected_process(&mut self) {
        if let Some(entry) = self.selected_port() {
            let pid = entry.pid;
            let port = entry.port;
            let proc_name = entry
                .process
                .as_ref()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "unknown".to_string());

            match self.controller.kill_process(pid) {
                Ok(()) => {
                    self.status.set(format!(
                        "Processo '{proc_name}' (PID {pid}) na porta {port} encerrado."
                    ));
                    self.refresh_data_quiet();
                }
                Err(err) => {
                    self.status.set(format!("Falha ao encerrar: {err}"));
                }
            }
        }
        self.mode = AppMode::Normal;
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) -> ToolAction {
        match self.mode {
            AppMode::Normal => self.handle_normal_keys(key),
            AppMode::Filtering => self.handle_filtering_keys(key),
            AppMode::ConfirmKill => self.handle_confirm_kill_keys(key),
            AppMode::Help => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter | KeyCode::Char('?')
                ) {
                    self.mode = AppMode::Normal;
                }
                ToolAction::Captured
            }
        }
    }

    fn handle_normal_keys(&mut self, key: KeyEvent) -> ToolAction {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return ToolAction::QuitApp;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                ToolAction::BackToHub
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.next_row();
                ToolAction::None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.previous_row();
                ToolAction::None
            }
            KeyCode::Char('K') | KeyCode::Char('x') | KeyCode::Delete => {
                if self.selected_port().is_some() {
                    self.mode = AppMode::ConfirmKill;
                    ToolAction::Captured
                } else {
                    ToolAction::None
                }
            }
            KeyCode::Char('r') => {
                self.refresh_data();
                ToolAction::None
            }
            KeyCode::Char('/') => {
                self.mode = AppMode::Filtering;
                ToolAction::Captured
            }
            KeyCode::Tab => {
                self.toggle_listening_filter();
                ToolAction::None
            }
            KeyCode::Char('?') | KeyCode::Char('h') => {
                self.mode = AppMode::Help;
                ToolAction::Captured
            }
            _ => ToolAction::None,
        }
    }

    fn handle_filtering_keys(&mut self, key: KeyEvent) -> ToolAction {
        match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                self.mode = AppMode::Normal;
            }
            KeyCode::Backspace => {
                self.filter_input.pop();
                self.apply_filter();
            }
            KeyCode::Char(c) => {
                self.filter_input.push(c);
                self.apply_filter();
            }
            _ => {}
        }
        ToolAction::Captured
    }

    fn handle_confirm_kill_keys(&mut self, key: KeyEvent) -> ToolAction {
        match key.code {
            KeyCode::Enter
            | KeyCode::Char('y')
            | KeyCode::Char('Y')
            | KeyCode::Char('s')
            | KeyCode::Char('S') => {
                self.kill_selected_process();
            }
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Char('q') => {
                self.mode = AppMode::Normal;
                self.status.set("Operacao cancelada.");
            }
            _ => {}
        }
        ToolAction::Captured
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{PortState, ProcessInfo, Protocol};
    use crate::error::PortGuardError;
    use std::sync::{Arc, Mutex};

    struct FakeScanner {
        entries: Vec<PortEntry>,
    }

    impl PortScanner for FakeScanner {
        fn scan_all(&self) -> Result<Vec<PortEntry>, PortGuardError> {
            Ok(self.entries.clone())
        }
    }

    struct FakeController {
        killed: Arc<Mutex<Vec<u32>>>,
    }

    impl ProcessController for FakeController {
        fn enrich_ports(&mut self, _ports: &mut [PortEntry]) {}

        fn kill_process(&self, pid: u32) -> Result<(), PortGuardError> {
            self.killed.lock().unwrap().push(pid);
            Ok(())
        }
    }

    fn sample_entry(port: u16, pid: u32, name: &str, state: PortState) -> PortEntry {
        PortEntry::new(
            port,
            Protocol::Tcp,
            state,
            "127.0.0.1".to_string(),
            pid,
            Some(ProcessInfo {
                pid,
                name: name.to_string(),
                exe_path: None,
                memory_bytes: 128 * 1024 * 1024,
                cmd_args: vec![],
            }),
        )
    }

    #[test]
    fn test_filter_uses_indices_and_kill_invokes_controller() {
        let killed = Arc::new(Mutex::new(Vec::new()));
        let scanner = FakeScanner {
            entries: vec![
                sample_entry(3000, 100, "node.exe", PortState::Listening),
                sample_entry(5432, 200, "postgres.exe", PortState::Listening),
                sample_entry(5432, 200, "postgres.exe", PortState::Established),
            ],
        };
        let controller = FakeController {
            killed: Arc::clone(&killed),
        };

        let mut app = PortGuardApp::with_backends(Box::new(scanner), Box::new(controller));
        assert_eq!(app.filtered_indices.len(), 2);

        app.filter_input = "postgres".to_string();
        app.apply_filter();
        assert_eq!(app.filtered_indices, vec![1]);
        assert_eq!(app.selected_port().unwrap().port, 5432);

        app.kill_selected_process();
        assert_eq!(*killed.lock().unwrap(), vec![200]);

        app.filter_input.clear();
        app.toggle_listening_filter();
        assert_eq!(app.filtered_indices.len(), 3);
    }
}
