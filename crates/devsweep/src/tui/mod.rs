//! Integração do DevSweep com o contrato `TuiTool` e runner standalone.

pub mod app;
pub mod events;
pub mod views;

pub use app::{App, ModalState};
pub use events::run_tui;

use crossterm::event::KeyEvent;
use ratatui::{Frame, layout::Rect};
use rusthub_core::ToolDescriptor;
use rusthub_tui::{ToolAction, TuiTool};

impl TuiTool for App {
    fn descriptor(&self) -> ToolDescriptor {
        crate::DESCRIPTOR
    }

    fn tick(&mut self) {
        self.process_scan_messages();
        self.process_clean_messages();
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        views::render(frame, self, area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> ToolAction {
        events::handle_key_event(self, key.code, key.modifiers)
    }

    fn captures_input(&self) -> bool {
        self.is_searching || self.is_cleaning || self.active_modal.is_some()
    }

    fn keybindings(&self) -> &[(&'static str, &'static str)] {
        views::KEYBINDINGS
    }
}
