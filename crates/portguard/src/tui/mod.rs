//! Integracao do PortGuard com o contrato `TuiTool` e runner standalone.

pub mod app;
pub mod views;

pub use app::{AppMode, PortGuardApp};

use anyhow::Result;
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::{Frame, layout::Rect};
use rusthub_core::ToolDescriptor;
use rusthub_tui::{TerminalSession, ToolAction, TuiTool};
use std::time::Duration;

impl TuiTool for PortGuardApp {
    fn descriptor(&self) -> ToolDescriptor {
        crate::DESCRIPTOR
    }

    fn tick(&mut self) {
        self.maybe_auto_refresh();
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        views::render(frame, self, area);
    }

    fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> ToolAction {
        self.handle_key_event(key)
    }

    fn captures_input(&self) -> bool {
        self.mode != AppMode::Normal
    }

    fn keybindings(&self) -> &[(&'static str, &'static str)] {
        views::KEYBINDINGS
    }
}

/// Executa o dashboard do PortGuard de forma standalone usando `TerminalSession` (RAII).
pub fn run_standalone_tui() -> Result<()> {
    let mut session = TerminalSession::enter()?;
    let mut app = PortGuardApp::new();
    let tick_rate = Duration::from_millis(100);

    loop {
        app.tick();
        session.terminal_mut().draw(|f| {
            let area = f.area();
            views::render(f, &mut app, area);
        })?;

        if event::poll(tick_rate)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match app.handle_key_event(key) {
                ToolAction::BackToHub | ToolAction::QuitApp => break,
                ToolAction::None | ToolAction::Captured => {}
            }
        }
    }

    Ok(())
}
