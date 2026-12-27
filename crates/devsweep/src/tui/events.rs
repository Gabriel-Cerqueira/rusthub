//! Loop de eventos standalone e despacho de teclado do DevSweep.

use crate::cleaner::DeletionMethod;
use crate::scanner::model::Ecosystem;
use crate::tui::app::{App, ModalState};
use crate::tui::views::render;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use rusthub_tui::{TerminalSession, ToolAction};
use std::time::Duration;

/// Executa o loop standalone do DevSweep usando `TerminalSession` (RAII + panic hook).
pub fn run_tui(mut app: App) -> Result<()> {
    let mut session = TerminalSession::enter()?;
    let tick_rate = Duration::from_millis(50);

    while !app.should_quit {
        app.process_scan_messages();
        app.process_clean_messages();

        session.terminal_mut().draw(|f| {
            let area = f.area();
            render(f, &mut app, area);
        })?;

        if event::poll(tick_rate)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match handle_key_event(&mut app, key.code, key.modifiers) {
                ToolAction::BackToHub | ToolAction::QuitApp => break,
                ToolAction::None | ToolAction::Captured => {}
            }
        }
    }

    Ok(())
}

/// Despacha teclas com base no contexto ativo (busca, modais ou navegacao).
pub fn handle_key_event(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> ToolAction {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
        app.should_quit = true;
        return ToolAction::QuitApp;
    }

    if app.is_cleaning {
        return ToolAction::Captured;
    }

    if app.is_searching {
        match code {
            KeyCode::Enter | KeyCode::Esc => {
                app.is_searching = false;
            }
            KeyCode::Backspace => {
                app.search_query.pop();
                app.reapply_filter_and_sort();
            }
            KeyCode::Char(c) => {
                app.search_query.push(c);
                app.reapply_filter_and_sort();
            }
            _ => {}
        }
        return ToolAction::Captured;
    }

    if let Some(modal) = app.active_modal {
        match modal {
            ModalState::ConfirmDelete => match code {
                KeyCode::Esc => app.active_modal = None,
                KeyCode::Char('t') | KeyCode::Char('T') => {
                    app.delete_method = DeletionMethod::Trash;
                }
                KeyCode::Char('p') | KeyCode::Char('P') => {
                    app.delete_method = DeletionMethod::Permanent;
                }
                KeyCode::Enter => {
                    app.active_modal = None;
                    app.execute_deletion();
                }
                _ => {}
            },
            ModalState::CleaningProgress => {}
            ModalState::Help => match code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') | KeyCode::Enter => {
                    app.active_modal = None;
                }
                _ => {}
            },
            ModalState::FilterEcosystem => {
                let selected = match code {
                    KeyCode::Esc => {
                        app.active_modal = None;
                        return ToolAction::Captured;
                    }
                    KeyCode::Char('0') => Some(None),
                    KeyCode::Char('1') => Some(Some(Ecosystem::Rust)),
                    KeyCode::Char('2') => Some(Some(Ecosystem::Node)),
                    KeyCode::Char('3') => Some(Some(Ecosystem::Python)),
                    KeyCode::Char('4') => Some(Some(Ecosystem::GradleJava)),
                    KeyCode::Char('5') => Some(Some(Ecosystem::DotNet)),
                    KeyCode::Char('6') => Some(Some(Ecosystem::CppCmake)),
                    KeyCode::Char('7') => Some(Some(Ecosystem::FlutterDart)),
                    KeyCode::Char('8') => Some(Some(Ecosystem::Elixir)),
                    KeyCode::Char('9') => Some(Some(Ecosystem::PhpComposer)),
                    _ => None,
                };
                if let Some(eco_filter) = selected {
                    app.ecosystem_filter = eco_filter;
                    app.active_modal = None;
                    app.reapply_filter_and_sort();
                }
            }
        }
        return ToolAction::Captured;
    }

    match code {
        KeyCode::Char('q') => {
            app.should_quit = true;
            ToolAction::BackToHub
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.move_cursor_up();
            ToolAction::None
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.move_cursor_down();
            ToolAction::None
        }
        KeyCode::PageUp => {
            app.move_cursor_page_up(10);
            ToolAction::None
        }
        KeyCode::PageDown => {
            app.move_cursor_page_down(10);
            ToolAction::None
        }
        KeyCode::Char(' ') => {
            app.toggle_selection_current();
            ToolAction::None
        }
        KeyCode::Char('a') | KeyCode::Char('A') => {
            app.toggle_select_all();
            ToolAction::None
        }
        KeyCode::Char('d') | KeyCode::Delete => {
            if app.selected_count() > 0 || app.current_selected_project().is_some() {
                app.active_modal = Some(ModalState::ConfirmDelete);
                ToolAction::Captured
            } else {
                ToolAction::None
            }
        }
        KeyCode::Char('s') => {
            app.cycle_sort();
            ToolAction::None
        }
        KeyCode::Char('f') => {
            app.active_modal = Some(ModalState::FilterEcosystem);
            ToolAction::Captured
        }
        KeyCode::Char('/') => {
            app.is_searching = true;
            ToolAction::Captured
        }
        KeyCode::Char('r') => {
            app.start_scan();
            ToolAction::None
        }
        KeyCode::Char('?') | KeyCode::Char('h') => {
            app.active_modal = Some(ModalState::Help);
            ToolAction::Captured
        }
        KeyCode::Esc => {
            if !app.search_query.is_empty() {
                app.search_query.clear();
                app.reapply_filter_and_sort();
                ToolAction::Captured
            } else {
                ToolAction::BackToHub
            }
        }
        _ => ToolAction::None,
    }
}
