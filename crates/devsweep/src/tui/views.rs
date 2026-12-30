//! Renderização `ratatui` do DevSweep dentro de qualquer `Rect`.

use crate::cleaner::DeletionMethod;
use crate::scanner::model::{Ecosystem, SortDirection, SortField, format_age, format_bytes};
use crate::tui::app::{App, ModalState};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Clear, Gauge, Paragraph, Row, Table, Wrap},
};
use rusthub_tui::{Theme, centered_rect, widgets::render_keybindings_help_modal};

const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub const KEYBINDINGS: &[(&str, &str)] = &[
    ("Up / Down / j / k", "Navigate project list"),
    ("PgUp / PgDown", "Jump page up/down"),
    ("Space", "Toggle selection of highlighted project"),
    ("a", "Toggle select all / deselect all"),
    ("d / Delete", "Open clean confirmation dialog"),
    ("s", "Cycle sort (Size -> Age -> Name -> Type)"),
    ("f", "Filter by ecosystem (all 9 ecosystems)"),
    ("/", "Live search query"),
    ("r", "Restart directory scan"),
    ("Esc", "Close modal / Clear search / Back"),
    ("q", "Return to Hub / Quit"),
];

pub fn render(f: &mut Frame, app: &mut App, area: Rect) {
    let theme = Theme::default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    render_header(f, app, chunks[0], &theme);
    render_body(f, app, chunks[1], &theme);
    render_footer(f, app, chunks[2], &theme);

    if let Some(modal) = app.active_modal {
        match modal {
            ModalState::ConfirmDelete => render_confirm_modal(f, app, area),
            ModalState::CleaningProgress => render_cleaning_progress_modal(f, app, area),
            ModalState::Help => render_keybindings_help_modal(
                f,
                area,
                "DevSweep Keybindings & Help",
                KEYBINDINGS,
                &theme,
            ),
            ModalState::FilterEcosystem => render_filter_modal(f, area, &theme),
        }
    }
}

fn render_header(f: &mut Frame, app: &App, area: Rect, theme: &Theme) {
    let scan_status_span = if app.is_cleaning {
        let tick = app
            .clean_progress_info
            .as_ref()
            .map(|p| p.spinner_tick)
            .unwrap_or(0);
        let spinner_char = SPINNER_FRAMES[tick % SPINNER_FRAMES.len()];
        Span::styled(
            format!(" [{spinner_char} CLEANING CACHES...] "),
            Style::default()
                .fg(Color::LightRed)
                .add_modifier(Modifier::BOLD),
        )
    } else if app.is_scanning {
        let path_text = app
            .current_scanning_dir
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "scanning...".to_string());
        let truncated = if path_text.len() > 35 {
            format!("...{}", &path_text[path_text.len().saturating_sub(32)..])
        } else {
            path_text
        };
        Span::styled(
            format!(" [SCANNING: {truncated}] "),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            format!(
                " [SCAN READY ({:.2}s)] ",
                app.elapsed_scan_millis as f64 / 1000.0
            ),
            Style::default().fg(theme.success),
        )
    };

    let stats_line = Line::from(vec![
        Span::styled(" DevSweep ", theme.active_tab()),
        scan_status_span,
        Span::raw(" | Projects: "),
        Span::styled(
            format!("{}", app.projects.len()),
            Style::default().fg(theme.accent),
        ),
        Span::raw(" | Total Cache: "),
        Span::styled(
            format_bytes(app.total_scanned_bytes),
            Style::default().fg(theme.warning),
        ),
        Span::raw(" | Selected: "),
        Span::styled(
            format!(
                "{} ({})",
                app.selected_count(),
                format_bytes(app.selected_bytes())
            ),
            Style::default()
                .fg(theme.secondary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | Freed: "),
        Span::styled(
            format_bytes(app.total_freed_bytes),
            Style::default().fg(theme.success),
        ),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(theme.border());

    f.render_widget(Paragraph::new(stats_line).block(block), area);
}

fn render_body(f: &mut Frame, app: &mut App, area: Rect, theme: &Theme) {
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(66), Constraint::Percentage(34)])
        .split(area);

    render_projects_table(f, app, body_chunks[0], theme);
    render_inspector(f, app, body_chunks[1], theme);
}

fn get_ecosystem_color(eco: Ecosystem) -> Color {
    match eco {
        Ecosystem::Rust => Color::Rgb(222, 100, 48),
        Ecosystem::Node => Color::Rgb(104, 187, 89),
        Ecosystem::Python => Color::Rgb(255, 212, 59),
        Ecosystem::GradleJava => Color::Rgb(231, 111, 81),
        Ecosystem::DotNet => Color::Rgb(81, 43, 212),
        Ecosystem::CppCmake => Color::Rgb(97, 175, 239),
        Ecosystem::FlutterDart => Color::Rgb(41, 182, 246),
        Ecosystem::Elixir => Color::Rgb(163, 112, 247),
        Ecosystem::PhpComposer => Color::Rgb(136, 146, 191),
    }
}

fn render_projects_table(f: &mut Frame, app: &mut App, area: Rect, theme: &Theme) {
    let sort_indicator = match app.sort_direction {
        SortDirection::Ascending => "^",
        SortDirection::Descending => "v",
    };

    let sort_label = match app.sort_field {
        SortField::Size => format!("Size {sort_indicator}"),
        SortField::Age => format!("Age {sort_indicator}"),
        SortField::Name => format!("Name {sort_indicator}"),
        SortField::Ecosystem => format!("Type {sort_indicator}"),
    };

    let filter_label = if let Some(eco) = app.ecosystem_filter {
        format!(" [Filter: {}]", eco.as_str())
    } else {
        String::new()
    };

    let search_label = if app.is_searching {
        format!(" [Search: {}_]", app.search_query)
    } else if !app.search_query.is_empty() {
        format!(" [Search: {}]", app.search_query)
    } else {
        String::new()
    };

    let title = format!(
        " Projects ({}/{}) - Sort: {}{} ",
        app.filtered_indices.len(),
        app.projects.len(),
        sort_label,
        if !search_label.is_empty() {
            &search_label
        } else {
            &filter_label
        }
    );

    let header_cells = ["  ", "Type", "Project", "Artifacts", "Size", "Modified"]
        .iter()
        .map(|h| Cell::from(*h).style(theme.title()));
    let header_row = Row::new(header_cells)
        .style(Style::default().bg(theme.header_bg))
        .height(1);

    let rows: Vec<Row> = app
        .filtered_indices
        .iter()
        .map(|&proj_idx| {
            let proj = &app.projects[proj_idx];
            let is_selected = app.selected_ids.contains(&proj.id);

            let check_mark = if is_selected { "[x]" } else { "[ ]" };
            let eco_badge = proj.ecosystem.badge();
            let eco_color = get_ecosystem_color(proj.ecosystem);

            let artifact_names: Vec<&str> =
                proj.artifacts.iter().map(|a| a.name.as_str()).collect();
            let artifacts_str = artifact_names.join(", ");

            let cells = vec![
                Cell::from(Span::styled(
                    check_mark,
                    if is_selected {
                        Style::default()
                            .fg(theme.success)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(theme.muted)
                    },
                )),
                Cell::from(Span::styled(
                    eco_badge,
                    Style::default().fg(eco_color).add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::raw(&proj.name)),
                Cell::from(Span::styled(
                    artifacts_str,
                    Style::default().fg(theme.muted),
                )),
                Cell::from(Span::styled(
                    format_bytes(proj.total_size_bytes),
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    format_age(proj.last_modified),
                    Style::default().fg(Color::Gray),
                )),
            ];

            Row::new(cells).height(1)
        })
        .collect();

    let widths = [
        Constraint::Length(4),
        Constraint::Length(8),
        Constraint::Percentage(32),
        Constraint::Percentage(26),
        Constraint::Length(10),
        Constraint::Length(12),
    ];

    let table = Table::new(rows, widths)
        .header(header_row)
        .row_highlight_style(theme.highlight())
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(theme.border_type)
                .border_style(if app.is_searching {
                    Style::default().fg(theme.warning)
                } else {
                    theme.border()
                }),
        );

    f.render_stateful_widget(table, area, &mut app.table_state);
}

fn render_inspector(f: &mut Frame, app: &App, area: Rect, theme: &Theme) {
    let block = Block::default()
        .title(" Project Details ")
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(theme.border());

    let content: Vec<Line> = if let Some(proj) = app.current_selected_project() {
        let eco_color = get_ecosystem_color(proj.ecosystem);

        let mut lines = vec![
            Line::from(vec![
                Span::styled("Name: ", Style::default().fg(theme.accent)),
                Span::styled(&proj.name, Style::default().add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("Ecosystem: ", Style::default().fg(theme.accent)),
                Span::styled(
                    proj.ecosystem.as_str(),
                    Style::default().fg(eco_color).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![Span::styled(
                "Root Path: ",
                Style::default().fg(theme.accent),
            )]),
            Line::from(vec![Span::styled(
                proj.root_path.to_string_lossy().to_string(),
                Style::default().fg(Color::Gray),
            )]),
            Line::from(vec![
                Span::styled("Total Cache: ", Style::default().fg(theme.accent)),
                Span::styled(
                    format_bytes(proj.total_size_bytes),
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Last Inactive: ", Style::default().fg(theme.accent)),
                Span::styled(
                    format_age(proj.last_modified),
                    Style::default().fg(theme.text),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "--- Artifact Breakdown ---",
                Style::default().fg(theme.muted),
            )),
        ];

        for art in &proj.artifacts {
            lines.push(Line::from(vec![
                Span::styled(
                    format!(" - {}: ", art.name),
                    Style::default().fg(theme.success),
                ),
                Span::styled(
                    format_bytes(art.size_bytes),
                    Style::default().fg(theme.warning),
                ),
                Span::styled(
                    format!(
                        " ({} files, {})",
                        art.file_count,
                        format_age(art.last_modified)
                    ),
                    Style::default().fg(theme.muted),
                ),
            ]));
        }

        lines
    } else {
        vec![
            Line::from("No project selected."),
            Line::from(""),
            Line::from("Use [Up/Down] to navigate."),
        ]
    };

    f.render_widget(
        Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_footer(f: &mut Frame, app: &App, area: Rect, theme: &Theme) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme.border_type)
        .border_style(theme.border());

    let content = if app.is_cleaning {
        Line::from(vec![Span::styled(
            "[Cleaning in progress... Please wait]",
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )])
    } else if let Some(msg) = app.status.active(std::time::Duration::from_secs(5)) {
        Line::from(vec![
            Span::styled(
                "Status: ",
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(msg, Style::default().fg(theme.text)),
        ])
    } else {
        Line::from(vec![
            Span::styled("[Space]", Style::default().fg(theme.accent)),
            Span::raw(" Select  "),
            Span::styled("[a]", Style::default().fg(theme.accent)),
            Span::raw(" All  "),
            Span::styled(
                "[d]",
                Style::default()
                    .fg(theme.danger)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Clean  "),
            Span::styled("[s]", Style::default().fg(theme.secondary)),
            Span::raw(" Sort  "),
            Span::styled("[f]", Style::default().fg(theme.secondary)),
            Span::raw(" Filter  "),
            Span::styled("[/]", Style::default().fg(theme.accent)),
            Span::raw(" Search  "),
            Span::styled("[r]", Style::default().fg(theme.success)),
            Span::raw(" Rescan  "),
            Span::styled("[?]", Style::default().fg(theme.text)),
            Span::raw(" Help  "),
            Span::styled("[q]", Style::default().fg(theme.warning)),
            Span::raw(" Back/Quit"),
        ])
    };

    f.render_widget(Paragraph::new(content).block(block), area);
}

fn render_confirm_modal(f: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(60, 48, area);
    f.render_widget(Clear, popup_area);

    let count = if app.selected_count() > 0 {
        app.selected_count()
    } else {
        1
    };

    let bytes = if app.selected_count() > 0 {
        app.selected_bytes()
    } else if let Some(p) = app.current_selected_project() {
        p.total_size_bytes
    } else {
        0
    };

    let (method_text, method_color) = match app.delete_method {
        DeletionMethod::Trash => ("Recycle Bin (Safe & Recoverable)", Color::Green),
        DeletionMethod::Permanent => ("Permanent Deletion (Non-recoverable)", Color::Red),
    };

    let text = vec![
        Line::from(vec![Span::styled(
            "Are you sure you want to clean the selected caches?",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Projects to clean: "),
            Span::styled(
                format!("{count}"),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("Total Space to Reclaim: "),
            Span::styled(
                format_bytes(bytes),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Deletion Method: "),
            Span::styled(
                method_text,
                Style::default()
                    .fg(method_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[T]",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Recycle Bin (Default)   "),
            Span::styled(
                "[P]",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Permanent Deletion"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[Enter] Confirm Execution",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("     "),
            Span::styled("[Esc] Cancel", Style::default().fg(Color::DarkGray)),
        ]),
    ];

    let block = Block::default()
        .title(" Confirm Cleanup ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Red));

    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false }),
        popup_area,
    );
}

fn render_cleaning_progress_modal(f: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(65, 42, area);
    f.render_widget(Clear, popup_area);

    let tick = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.spinner_tick)
        .unwrap_or(0);
    let spinner_char = SPINNER_FRAMES[tick % SPINNER_FRAMES.len()];

    let current_step = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.current_step)
        .unwrap_or(0);
    let total_steps = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.total_steps)
        .unwrap_or(1)
        .max(1);

    let project_name = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.project_name.as_str())
        .unwrap_or("...");
    let artifact_name = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.artifact_name.as_str())
        .unwrap_or("...");
    let freed_so_far = app
        .clean_progress_info
        .as_ref()
        .map(|p| p.bytes_freed_so_far)
        .unwrap_or(0);

    let progress_ratio = (current_step as f64 / total_steps as f64).clamp(0.0, 1.0);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(popup_area);

    let method_str = match app.delete_method {
        DeletionMethod::Trash => "Moving to OS Recycle Bin (Safe)",
        DeletionMethod::Permanent => "Permanently deleting from disk",
    };

    f.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            format!(" {spinner_char} Cleaning Artifacts in Progress... "),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        chunks[0],
    );

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(Color::Cyan).bg(Color::Rgb(30, 35, 45)))
        .ratio(progress_ratio)
        .label(format!(
            "{current_step}/{total_steps} ({}%)",
            (progress_ratio * 100.0) as usize
        ));
    f.render_widget(gauge, chunks[1]);

    let details_lines = vec![
        Line::from(vec![
            Span::styled("Current Project: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                project_name,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("  |  Artifact: ", Style::default().fg(Color::DarkGray)),
            Span::styled(artifact_name, Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::styled("Freed so far: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format_bytes(freed_so_far),
                Style::default().fg(Color::Yellow),
            ),
            Span::styled("  |  Mode: ", Style::default().fg(Color::DarkGray)),
            Span::styled(method_str, Style::default().fg(Color::Gray)),
        ]),
    ];
    f.render_widget(
        Paragraph::new(details_lines).alignment(Alignment::Center),
        chunks[2],
    );

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Please wait, disk I/O in progress...",
            Style::default().fg(Color::DarkGray),
        )))
        .alignment(Alignment::Center),
        chunks[3],
    );

    let block = Block::default()
        .title(" Cleanup in Progress ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Yellow));
    f.render_widget(block, popup_area);
}

fn render_filter_modal(f: &mut Frame, area: Rect, theme: &Theme) {
    let popup_area = centered_rect(54, 52, area);
    f.render_widget(Clear, popup_area);

    let options = [
        ("0", "All Ecosystems (Clear Filter)"),
        ("1", "Rust (Cargo target)"),
        ("2", "Node.js (node_modules, .next, etc.)"),
        ("3", "Python (.venv, __pycache__, etc.)"),
        ("4", "Java / Gradle (build, .gradle, out)"),
        ("5", ".NET / C# (bin, obj)"),
        ("6", "C / C++ / CMake (build, cmake-build-*)"),
        ("7", "Flutter / Dart (.dart_tool, build)"),
        ("8", "Elixir (_build, deps)"),
        ("9", "PHP / Composer (vendor)"),
    ];

    let rows: Vec<Row> = options
        .iter()
        .map(|(num, label)| {
            Row::new(vec![
                Cell::from(Span::styled(
                    format!("[{num}]"),
                    Style::default().fg(theme.warning),
                )),
                Cell::from(Span::raw(*label)),
            ])
        })
        .collect();

    let table = Table::new(rows, [Constraint::Length(6), Constraint::Percentage(85)]).block(
        Block::default()
            .title(" Filter by Ecosystem (Press 0-9 or Esc) ")
            .borders(Borders::ALL)
            .border_type(theme.border_type)
            .border_style(Style::default().fg(theme.secondary)),
    );

    f.render_widget(table, popup_area);
}
