//! Renderização `ratatui` do painel PortGuard dentro de qualquer `Rect`.

use crate::tui::app::{AppMode, PortGuardApp};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table},
};
use rusthub_core::format::format_bytes;
use rusthub_tui::{Theme, centered_rect, widgets::render_keybindings_help_modal};

pub const KEYBINDINGS: &[(&str, &str)] = &[
    ("Up / k, Down / j", "Navegar pelas portas"),
    ("Shift+K / x", "Encerrar processo selecionado"),
    ("/", "Filtrar por nome, PID, porta ou tag"),
    ("Tab", "Alternar ESCUTANDO / TODAS as conexoes"),
    ("r", "Atualizar dados"),
    ("? / h", "Abrir esta ajuda"),
    ("q / Esc", "Voltar ao Hub / Sair"),
];

/// Renderiza o frame completo do PortGuard dentro da área `area`.
pub fn render(frame: &mut Frame, app: &mut PortGuardApp, area: Rect) {
    let theme = Theme::default();
    let has_filter = app.mode == AppMode::Filtering || !app.filter_input.is_empty();

    let constraints = if has_filter {
        vec![
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ]
    } else {
        vec![
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ]
    };

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let mut idx = 0;
    render_header(frame, app, main_chunks[idx], &theme);
    idx += 1;

    if has_filter {
        render_filter_bar(frame, app, main_chunks[idx], &theme);
        idx += 1;
    }

    render_body(frame, app, main_chunks[idx], &theme);
    idx += 1;

    render_footer(frame, app, main_chunks[idx], &theme);

    match app.mode {
        AppMode::ConfirmKill => render_confirm_kill_modal(frame, app, area),
        AppMode::Help => {
            render_keybindings_help_modal(frame, area, "Atalhos do PortGuard", KEYBINDINGS, &theme)
        }
        _ => {}
    }
}

fn render_header(frame: &mut Frame, app: &PortGuardApp, area: Rect, theme: &Theme) {
    let mode_label = if app.show_all_connections {
        Span::styled(
            " [TODAS AS CONEXOES] ",
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " [ESCUTANDO] ",
            Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD),
        )
    };

    let total_ram: u64 = app
        .filtered_ports()
        .filter_map(|p| p.process.as_ref().map(|proc| proc.memory_bytes))
        .sum();

    let title_line = Line::from(vec![
        Span::styled(" PortGuard ", theme.title()),
        Span::styled(
            format!("v{}", env!("CARGO_PKG_VERSION")),
            Style::default().fg(theme.muted),
        ),
        Span::raw("  "),
        mode_label,
        Span::raw(" | "),
        Span::styled(
            format!("Portas: {}", app.filtered_indices.len()),
            Style::default().fg(theme.text),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("RAM Dev Total: {}", format_bytes(total_ram)),
            Style::default().fg(theme.secondary),
        ),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(theme.accent));

    frame.render_widget(Paragraph::new(title_line).block(block), area);
}

fn render_filter_bar(frame: &mut Frame, app: &PortGuardApp, area: Rect, theme: &Theme) {
    let is_editing = app.mode == AppMode::Filtering;
    let border_color = if is_editing {
        theme.warning
    } else {
        theme.muted
    };

    let text = if app.filter_input.is_empty() && is_editing {
        "Filtrar por porta, PID, processo ou tag... (Enter ou Esc para sair)"
    } else {
        &app.filter_input
    };

    let filter_text = Line::from(vec![
        Span::styled(
            "Filtro: ",
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            text,
            if is_editing && app.filter_input.is_empty() {
                Style::default().fg(theme.muted)
            } else {
                Style::default().fg(theme.text)
            },
        ),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(border_color));

    frame.render_widget(Paragraph::new(filter_text).block(block), area);
}

fn render_body(frame: &mut Frame, app: &mut PortGuardApp, area: Rect, theme: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);

    render_ports_table(frame, app, chunks[0], theme);
    render_process_details(frame, app, chunks[1], theme);
}

fn render_ports_table(frame: &mut Frame, app: &mut PortGuardApp, area: Rect, theme: &Theme) {
    let header_cells = ["PORTA", "PROTO", "PID", "PROCESSO", "RAM", "TAG", "ESTADO"]
        .iter()
        .map(|h| {
            Cell::from(*h).style(
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD),
            )
        });
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows: Vec<Row> = app
        .filtered_indices
        .iter()
        .enumerate()
        .filter_map(|(display_idx, &raw_idx)| {
            let p = app.raw_ports.get(raw_idx)?;
            let (proc_name, ram) = match &p.process {
                Some(proc) => (proc.name.as_str(), proc.formatted_memory()),
                None => ("-", "-".to_string()),
            };

            let tag = p.dev_tag.unwrap_or("-");

            let row_style = if display_idx % 2 == 0 {
                Style::default().fg(theme.text)
            } else {
                Style::default().fg(Color::Rgb(200, 200, 200))
            };

            Some(
                Row::new(vec![
                    Cell::from(p.port.to_string()),
                    Cell::from(p.protocol.to_string()),
                    Cell::from(p.pid.to_string()),
                    Cell::from(proc_name),
                    Cell::from(ram),
                    Cell::from(tag),
                    Cell::from(p.state.to_string()),
                ])
                .style(row_style),
            )
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Length(6),
        Constraint::Length(8),
        Constraint::Length(18),
        Constraint::Length(10),
        Constraint::Length(14),
        Constraint::Min(10),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(theme.highlight())
        .block(
            Block::default()
                .title(" Portas Ativas ")
                .borders(Borders::ALL)
                .border_type(theme.border_type)
                .border_style(Style::default().fg(theme.accent)),
        );

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

fn render_process_details(frame: &mut Frame, app: &PortGuardApp, area: Rect, theme: &Theme) {
    let block = Block::default()
        .title(" Detalhes do Processo ")
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(theme.accent));

    let content = if let Some(p) = app.selected_port() {
        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "Porta Local:  ",
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} ({})", p.port, p.protocol),
                    Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Endereco IP:  ", Style::default().fg(theme.warning)),
                Span::raw(&p.local_ip),
            ]),
            Line::from(vec![
                Span::styled("Estado:       ", Style::default().fg(theme.warning)),
                Span::styled(p.state.to_string(), Style::default().fg(theme.success)),
            ]),
        ];

        if let Some(tag) = p.dev_tag {
            lines.push(Line::from(vec![
                Span::styled("Dev Tag:      ", Style::default().fg(theme.warning)),
                Span::styled(
                    format!("[{tag}]"),
                    Style::default()
                        .fg(theme.secondary)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        }

        lines.push(Line::raw(""));
        lines.push(Line::styled(
            "--- Metadados do Processo ---",
            Style::default().fg(theme.muted),
        ));
        lines.push(Line::from(vec![
            Span::styled("PID:          ", Style::default().fg(theme.accent)),
            Span::styled(p.pid.to_string(), Style::default().fg(theme.text)),
        ]));

        if let Some(proc) = &p.process {
            lines.push(Line::from(vec![
                Span::styled("Nome:         ", Style::default().fg(theme.accent)),
                Span::styled(
                    &proc.name,
                    Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Memoria RAM:  ", Style::default().fg(theme.accent)),
                Span::styled(proc.formatted_memory(), Style::default().fg(theme.success)),
            ]));

            if let Some(path) = &proc.exe_path {
                lines.push(Line::raw(""));
                lines.push(Line::styled(
                    "Caminho do Executavel:",
                    Style::default().fg(theme.accent),
                ));
                lines.push(Line::styled(path, Style::default().fg(theme.muted)));
            }

            if !proc.cmd_args.is_empty() {
                lines.push(Line::raw(""));
                lines.push(Line::styled(
                    "Argumentos:",
                    Style::default().fg(theme.accent),
                ));
                lines.push(Line::styled(
                    proc.cmd_args.join(" "),
                    Style::default().fg(theme.muted),
                ));
            }
        } else {
            lines.push(Line::styled(
                "Sem metadados adicionais do processo.",
                Style::default().fg(theme.muted),
            ));
        }

        lines
    } else {
        vec![Line::styled(
            "Nenhuma porta selecionada.",
            Style::default().fg(theme.muted),
        )]
    };

    frame.render_widget(Paragraph::new(content).block(block), area);
}

fn render_footer(frame: &mut Frame, app: &PortGuardApp, area: Rect, theme: &Theme) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(theme.border());

    let content = if let Some(status) = app.get_active_status() {
        Line::from(vec![
            Span::styled(
                "Status: ",
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(status, Style::default().fg(theme.text)),
        ])
    } else {
        Line::from(vec![
            Span::styled("[q]", Style::default().fg(theme.warning)),
            Span::raw(" Voltar/Sair  "),
            Span::styled(
                "[Shift+K]",
                Style::default()
                    .fg(theme.danger)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Encerrar  "),
            Span::styled("[r]", Style::default().fg(theme.success)),
            Span::raw(" Atualizar  "),
            Span::styled("[/]", Style::default().fg(theme.accent)),
            Span::raw(" Filtrar  "),
            Span::styled("[Tab]", Style::default().fg(theme.secondary)),
            Span::raw(" Modo  "),
            Span::styled("[?]", Style::default().fg(theme.text)),
            Span::raw(" Ajuda"),
        ])
    };

    frame.render_widget(Paragraph::new(content).block(block), area);
}

fn render_confirm_kill_modal(frame: &mut Frame, app: &PortGuardApp, area: Rect) {
    let popup_area = centered_rect(55, 32, area);
    frame.render_widget(Clear, popup_area);

    let (proc_name, pid, port) = if let Some(p) = app.selected_port() {
        let name = p
            .process
            .as_ref()
            .map(|pr| pr.name.as_str())
            .unwrap_or("unknown");
        (name, p.pid, p.port)
    } else {
        ("unknown", 0, 0)
    };

    let lines = vec![
        Line::raw(""),
        Line::from(vec![
            Span::styled(
                "AVISO: ",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw("Encerrar este processo?"),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Processo: ", Style::default().fg(Color::Yellow)),
            Span::styled(
                proc_name,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("PID:      ", Style::default().fg(Color::Yellow)),
            Span::styled(pid.to_string(), Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Porta:    ", Style::default().fg(Color::Yellow)),
            Span::styled(
                port.to_string(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled(
                " [Enter/S] Encerrar ",
                Style::default()
                    .bg(Color::Red)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled(
                " [Esc/N] Cancelar ",
                Style::default().bg(Color::DarkGray).fg(Color::White),
            ),
        ]),
    ];

    let block = Block::default()
        .title(" Confirmar Encerramento ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Red));

    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(block),
        popup_area,
    );
}
