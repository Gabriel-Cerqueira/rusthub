//! Paleta e estilos padronizados das interfaces de terminal do RustHub.

use ratatui::{
    style::{Color, Modifier, Style},
    widgets::BorderType,
};

/// Tema visual compartilhado entre o Hub e as ferramentas plugadas.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub accent: Color,
    pub secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub muted: Color,
    pub text: Color,
    pub highlight_bg: Color,
    pub header_bg: Color,
    pub border_type: BorderType,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            accent: Color::Cyan,
            secondary: Color::Magenta,
            success: Color::Green,
            warning: Color::Yellow,
            danger: Color::Red,
            muted: Color::DarkGray,
            text: Color::White,
            highlight_bg: Color::Rgb(34, 52, 86),
            header_bg: Color::Rgb(24, 28, 36),
            border_type: BorderType::Rounded,
        }
    }
}

impl Theme {
    pub fn title(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn highlight(&self) -> Style {
        Style::default()
            .bg(self.highlight_bg)
            .fg(self.text)
            .add_modifier(Modifier::BOLD)
    }

    pub fn active_tab(&self) -> Style {
        Style::default()
            .fg(Color::Black)
            .bg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn inactive_tab(&self) -> Style {
        Style::default().fg(Color::Gray)
    }

    pub fn border(&self) -> Style {
        Style::default().fg(self.muted)
    }
}
