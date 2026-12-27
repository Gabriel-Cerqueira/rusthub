//! Widgets reutilizaveis para modais de ajuda e cabecalhos no RustHub.

use crate::layout::centered_rect;
use crate::theme::Theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Rect},
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Clear, Row, Table},
};

/// Renderiza um modal centralizado de atalhos de teclado a partir de pares `(tecla, descricao)`.
pub fn render_keybindings_help_modal(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    bindings: &[(&str, &str)],
    theme: &Theme,
) {
    let popup_area = centered_rect(60, 55, area);
    frame.render_widget(Clear, popup_area);

    let rows: Vec<Row> = bindings
        .iter()
        .map(|(key, desc)| {
            Row::new(vec![
                Cell::from(Span::styled(
                    *key,
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::raw(*desc)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [Constraint::Percentage(35), Constraint::Percentage(65)],
    )
    .block(
        Block::default()
            .title(format!(" {title} "))
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(theme.border_type)
            .border_style(Style::default().fg(theme.accent)),
    );

    frame.render_widget(table, popup_area);
}
