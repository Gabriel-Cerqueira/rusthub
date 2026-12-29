//! Shell TUI unificado do RustHub com abas dinâmicas e menu Launcher.

use crate::registry::{ToolEntry, build_registry};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
};
use rusthub_tui::{TerminalSession, Theme, ToolAction};
use std::path::PathBuf;
use std::time::Duration;

enum ActiveView {
    Launcher,
    Tool(usize),
}

struct HubState {
    registry: Vec<ToolEntry>,
    active: ActiveView,
    launcher_state: TableState,
    launcher_index: usize,
    should_quit: bool,
    theme: Theme,
}

impl HubState {
    fn new(initial_tool_id: Option<&str>, sweep_path: Option<PathBuf>) -> Self {
        let mut registry = build_registry(sweep_path);
        let mut active = ActiveView::Launcher;

        if let Some(id) = initial_tool_id
            && let Some(idx) = registry.iter().position(|e| e.descriptor.id == id)
        {
            registry[idx].ensure_loaded();
            active = ActiveView::Tool(idx);
        }

        let mut launcher_state = TableState::default();
        if !registry.is_empty() {
            launcher_state.select(Some(0));
        }

        Self {
            registry,
            active,
            launcher_state,
            launcher_index: 0,
            should_quit: false,
            theme: Theme::default(),
        }
    }

    fn tick_all_loaded(&mut self) {
        for entry in &mut self.registry {
            entry.tick_if_loaded();
        }
    }

    fn switch_to_tool(&mut self, index: usize) {
        if index < self.registry.len() {
            self.registry[index].ensure_loaded();
            self.active = ActiveView::Tool(index);
        }
    }

    fn cycle_next_tool(&mut self) {
        if self.registry.is_empty() {
            return;
        }
        let next = match self.active {
            ActiveView::Launcher => 0,
            ActiveView::Tool(idx) => (idx + 1) % self.registry.len(),
        };
        self.switch_to_tool(next);
    }

    fn handle_key(&mut self, key: KeyEvent) {
        // Atalhos universais de encerramento do RustHub
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('q'))
        {
            self.should_quit = true;
            return;
        }

        match self.active {
            ActiveView::Launcher => self.handle_launcher_key(key),
            ActiveView::Tool(idx) => self.handle_tool_key(idx, key),
        }
    }

    fn handle_launcher_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') if !self.registry.is_empty() => {
                self.launcher_index = if self.launcher_index > 0 {
                    self.launcher_index - 1
                } else {
                    self.registry.len() - 1
                };
                self.launcher_state.select(Some(self.launcher_index));
            }
            KeyCode::Down | KeyCode::Char('j') if !self.registry.is_empty() => {
                self.launcher_index = (self.launcher_index + 1) % self.registry.len();
                self.launcher_state.select(Some(self.launcher_index));
            }
            KeyCode::Enter => self.switch_to_tool(self.launcher_index),
            KeyCode::F(n) if n >= 2 => {
                let target = (n - 2) as usize;
                self.switch_to_tool(target);
            }
            KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                let target = (c as u8 - b'1') as usize;
                self.switch_to_tool(target);
            }
            KeyCode::Tab if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cycle_next_tool();
            }
            _ => {}
        }
    }

    fn handle_tool_key(&mut self, idx: usize, key: KeyEvent) {
        let captures = self.registry[idx].ensure_loaded().captures_input();

        if !captures {
            match key.code {
                KeyCode::F(1) => {
                    self.active = ActiveView::Launcher;
                    return;
                }
                KeyCode::F(n) if n >= 2 => {
                    let target = (n - 2) as usize;
                    if target < self.registry.len() {
                        self.switch_to_tool(target);
                        return;
                    }
                }
                KeyCode::Tab if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.cycle_next_tool();
                    return;
                }
                _ => {}
            }
        }

        let action = self.registry[idx].ensure_loaded().handle_key(key);
        match action {
            ToolAction::BackToHub => self.active = ActiveView::Launcher,
            ToolAction::QuitApp => self.should_quit = true,
            ToolAction::None | ToolAction::Captured => {}
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        let root_area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(6)])
            .split(root_area);

        self.render_tab_bar(frame, chunks[0]);

        match self.active {
            ActiveView::Launcher => self.render_launcher(frame, chunks[1]),
            ActiveView::Tool(idx) => {
                self.registry[idx].ensure_loaded().render(frame, chunks[1]);
            }
        }
    }

    fn render_tab_bar(&self, frame: &mut Frame, area: Rect) {
        let mut spans = vec![
            Span::styled(" RustHub ", self.theme.title()),
            Span::raw(" "),
        ];

        let hub_style = if matches!(self.active, ActiveView::Launcher) {
            self.theme.active_tab()
        } else {
            self.theme.inactive_tab()
        };
        spans.push(Span::styled(" [F1] Hub ", hub_style));
        spans.push(Span::raw(" "));

        for (i, entry) in self.registry.iter().enumerate() {
            let f_key = i + 2;
            let loaded_mark = if entry.is_loaded() { "*" } else { "" };
            let label = format!(
                " [F{f_key}] {}{loaded_mark} ",
                entry.descriptor.display_name
            );
            let style = match self.active {
                ActiveView::Tool(active_idx) if active_idx == i => self.theme.active_tab(),
                _ => self.theme.inactive_tab(),
            };
            spans.push(Span::styled(label, style));
            spans.push(Span::raw(" "));
        }

        spans.push(Span::styled(
            "  | [Ctrl+Tab] Switch  [Ctrl+Q] Quit",
            Style::default().fg(self.theme.muted),
        ));

        let bar =
            Paragraph::new(Line::from(spans)).style(Style::default().bg(self.theme.header_bg));
        frame.render_widget(bar, area);
    }

    fn render_launcher(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Min(6),
                Constraint::Length(3),
            ])
            .margin(1)
            .split(area);

        let welcome = Paragraph::new(vec![
            Line::styled(
                "Bem-vindo ao RustHub",
                self.theme.title().add_modifier(Modifier::BOLD),
            ),
            Line::styled(
                "Suite modular de ferramentas Rust. Escolha uma ferramenta abaixo para iniciar (carregamento sob demanda).",
                Style::default().fg(self.theme.text),
            ),
        ])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(self.theme.border_type)
                .border_style(Style::default().fg(self.theme.accent)),
        );
        frame.render_widget(welcome, chunks[0]);

        let header = Row::new(
            ["#", "ID", "FERRAMENTA", "VERSAO", "DESCRICAO"]
                .into_iter()
                .map(|h| Cell::from(h).style(self.theme.title())),
        )
        .style(Style::default().bg(self.theme.header_bg))
        .height(1);

        let rows: Vec<Row> = self
            .registry
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let d = entry.descriptor;
                let status = if entry.is_loaded() { " (ativa)" } else { "" };
                Row::new(vec![
                    Cell::from(format!("[{}]", i + 1)),
                    Cell::from(d.id),
                    Cell::from(format!("{}{status}", d.display_name)),
                    Cell::from(format!("v{}", d.version)),
                    Cell::from(d.summary),
                ])
                .height(2)
            })
            .collect();

        let table = Table::new(
            rows,
            [
                Constraint::Length(5),
                Constraint::Length(10),
                Constraint::Length(20),
                Constraint::Length(10),
                Constraint::Min(24),
            ],
        )
        .header(header)
        .row_highlight_style(self.theme.highlight())
        .block(
            Block::default()
                .title(" Ferramentas Registradas ")
                .borders(Borders::ALL)
                .border_type(self.theme.border_type)
                .border_style(self.theme.border()),
        );
        frame.render_stateful_widget(table, chunks[1], &mut self.launcher_state);

        let footer = Paragraph::new(Line::from(vec![
            Span::styled("[Enter / 1-9]", Style::default().fg(self.theme.accent)),
            Span::raw(" Abrir ferramenta   "),
            Span::styled("[Up/Down ou j/k]", Style::default().fg(self.theme.warning)),
            Span::raw(" Navegar   "),
            Span::styled("[F1..Fn]", Style::default().fg(self.theme.secondary)),
            Span::raw(" Trocar aba   "),
            Span::styled("[q / Esc]", Style::default().fg(self.theme.danger)),
            Span::raw(" Sair"),
        ]))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(self.theme.border_type)
                .border_style(self.theme.border()),
        );
        frame.render_widget(footer, chunks[2]);
    }
}

/// Inicia o Hub TUI unificado com restauração segura via `TerminalSession`.
pub fn run_hub(initial_tool_id: Option<&str>, sweep_path: Option<PathBuf>) -> Result<()> {
    let mut session = TerminalSession::enter()?;
    let mut hub = HubState::new(initial_tool_id, sweep_path);
    let tick_rate = Duration::from_millis(50);

    while !hub.should_quit {
        hub.tick_all_loaded();

        session.terminal_mut().draw(|frame| {
            hub.render(frame);
        })?;

        if event::poll(tick_rate)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            hub.handle_key(key);
        }
    }

    Ok(())
}
