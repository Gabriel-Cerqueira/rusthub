//! Gerenciamento seguro do ciclo de vida do terminal via RAII (`Drop`) e panic hook.

use anyhow::Result;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{Stdout, stdout};
use std::sync::Once;

static PANIC_HOOK_ONCE: Once = Once::new();

/// Sessão ativa do terminal em raw mode e tela alternativa.
///
/// Ao sair de escopo (`Drop`), restaura automaticamente o estado normal do terminal
/// e exibe novamente o cursor.
pub struct TerminalSession {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalSession {
    /// Entra em raw mode, ativa a tela alternativa e garante restauração mesmo em caso de pânico.
    pub fn enter() -> Result<Self> {
        install_panic_hook();

        enable_raw_mode()?;
        let mut out = stdout();
        execute!(out, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(out);
        let terminal = Terminal::new(backend)?;

        Ok(Self { terminal })
    }

    /// Retorna referência mutável ao terminal `ratatui` para desenhar frames.
    pub fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = restore_terminal_raw();
        let _ = self.terminal.show_cursor();
    }
}

fn install_panic_hook() {
    PANIC_HOOK_ONCE.call_once(|| {
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = restore_terminal_raw();
            original_hook(info);
        }));
    });
}

fn restore_terminal_raw() -> std::io::Result<()> {
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;
    Ok(())
}
