//! View GPUI do DevSweep com scanner/cleaner assíncronos e lista virtualizada (`uniform_list`).

use crate::cleaner::{CleanMessage, DeletionMethod, clean_projects_threaded};
use crate::gui::state::{ALL_ECOSYSTEMS, filter_and_sort_projects, selected_stats};
use crate::scanner::model::{
    Ecosystem, ProjectInfo, ScanMessage, SortDirection, SortField, format_age, format_bytes,
};
use crate::scanner::walker::scan_path;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, Render, Styled as _, Subscription, Task,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use rusthub_gpui::components::{empty_state, page_header, pill_badge, stat_card, table_header_bar};
use rusthub_gpui::palette;
use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_millis(80);

/// Painel interativo do DevSweep renderizado dentro do Hub GPUI.
pub struct DevSweepView {
    root_path: PathBuf,
    path_input: Entity<InputState>,
    search_input: Entity<InputState>,
    search_query: String,
    scroll_handle: UniformListScrollHandle,
    projects: Vec<ProjectInfo>,
    filtered_indices: Vec<usize>,
    selected_ids: HashSet<String>,
    ecosystem_filter: Option<Ecosystem>,
    sort_field: SortField,
    sort_direction: SortDirection,
    delete_method: DeletionMethod,
    is_scanning: bool,
    current_scanning_dir: Option<PathBuf>,
    scan_cancel: Arc<AtomicBool>,
    is_cleaning: bool,
    clean_step: (usize, usize),
    clean_current_label: Option<String>,
    total_scanned_bytes: u64,
    total_freed_bytes: u64,
    elapsed_scan_millis: u128,
    _scan_poller: Option<Task<()>>,
    _clean_poller: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl DevSweepView {
    pub fn new(initial_path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_path = initial_path
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));

        let initial_path_str = root_path.to_string_lossy().to_string();
        let path_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx).placeholder("Pasta raiz para varredura...");
            state.set_value(initial_path_str, window, cx);
            state
        });
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Buscar por projeto, caminho ou artefato...")
        });

        let path_sub = cx.subscribe(&path_input, |this, input, event, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                let raw = input.read(cx).value().trim().to_string();
                if !raw.is_empty() {
                    this.root_path = PathBuf::from(raw);
                    this.start_scan(cx);
                }
            }
        });

        let search_sub = cx.subscribe(&search_input, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = input.read(cx).value().to_string();
                this.reapply_filter_and_sort();
                cx.notify();
            }
        });

        let mut view = Self {
            root_path,
            path_input,
            search_input,
            search_query: String::new(),
            scroll_handle: UniformListScrollHandle::new(),
            projects: Vec::new(),
            filtered_indices: Vec::new(),
            selected_ids: HashSet::new(),
            ecosystem_filter: None,
            sort_field: SortField::Size,
            sort_direction: SortDirection::Descending,
            delete_method: DeletionMethod::Trash,
            is_scanning: false,
            current_scanning_dir: None,
            scan_cancel: Arc::new(AtomicBool::new(false)),
            is_cleaning: false,
            clean_step: (0, 0),
            clean_current_label: None,
            total_scanned_bytes: 0,
            total_freed_bytes: 0,
            elapsed_scan_millis: 0,
            _scan_poller: None,
            _clean_poller: None,
            _subs: vec![path_sub, search_sub],
        };
        view.start_scan(cx);
        view
    }

    fn reapply_filter_and_sort(&mut self) {
        self.filtered_indices = filter_and_sort_projects(
            &self.projects,
            &self.search_query,
            self.ecosystem_filter,
            self.sort_field,
            self.sort_direction,
        );
    }

    fn start_scan(&mut self, cx: &mut Context<Self>) {
        if self.is_cleaning {
            return;
        }
        if self.is_scanning {
            self.scan_cancel.store(true, Ordering::Relaxed);
        }

        self.projects.clear();
        self.filtered_indices.clear();
        self.selected_ids.clear();
        self.total_scanned_bytes = 0;
        self.elapsed_scan_millis = 0;
        self.current_scanning_dir = Some(self.root_path.clone());
        self.is_scanning = true;

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.scan_cancel = Arc::clone(&cancel_flag);
        let (tx, rx) = channel();
        let scan_root = self.root_path.clone();

        thread::spawn(move || {
            scan_path(scan_root, tx, cancel_flag);
        });

        self._scan_poller = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let mut finished = false;
                let update_res = this.update(cx, |view, cx| {
                    let mut changed = false;
                    let mut needs_resort = false;
                    while let Ok(msg) = rx.try_recv() {
                        changed = true;
                        match msg {
                            ScanMessage::Started { root } => {
                                view.current_scanning_dir = Some(root);
                            }
                            ScanMessage::ScanningDirectory(path) => {
                                view.current_scanning_dir = Some(path);
                            }
                            ScanMessage::ProjectFound(project) => {
                                view.total_scanned_bytes += project.total_size_bytes;
                                view.projects.push(*project);
                                needs_resort = true;
                            }
                            ScanMessage::Finished {
                                total_bytes,
                                elapsed_millis,
                                ..
                            } => {
                                view.is_scanning = false;
                                view.current_scanning_dir = None;
                                view.total_scanned_bytes = total_bytes;
                                view.elapsed_scan_millis = elapsed_millis;
                                needs_resort = true;
                                finished = true;
                            }
                            ScanMessage::Error(_) => {
                                view.is_scanning = false;
                                view.current_scanning_dir = None;
                                finished = true;
                            }
                        }
                    }
                    if needs_resort {
                        view.reapply_filter_and_sort();
                    }
                    if changed {
                        cx.notify();
                    }
                });
                if update_res.is_err() || finished {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn cancel_scan(&mut self, cx: &mut Context<Self>) {
        if self.is_scanning {
            self.scan_cancel.store(true, Ordering::Relaxed);
            cx.notify();
        }
    }

    fn pick_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Escolher diretorio para varredura".into()),
        });
        let path_input = self.path_input.clone();
        let weak_view = cx.weak_entity();

        window
            .spawn(cx, async move |cx| {
                let Ok(Ok(Some(paths))) = rx.await else {
                    return;
                };
                let Some(selected) = paths.into_iter().next() else {
                    return;
                };
                let display = selected.to_string_lossy().to_string();
                let _ = cx.update(|window, cx| {
                    path_input.update(cx, |input, cx| {
                        input.set_value(display, window, cx);
                    });
                    let _ = weak_view.update(cx, |view, cx| {
                        view.root_path = selected;
                        view.start_scan(cx);
                    });
                });
            })
            .detach();
    }

    fn set_sort(&mut self, field: SortField, cx: &mut Context<Self>) {
        if self.sort_field == field {
            self.sort_direction = match self.sort_direction {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            };
        } else {
            self.sort_field = field;
            self.sort_direction = match field {
                SortField::Size | SortField::Age => SortDirection::Descending,
                SortField::Name | SortField::Ecosystem => SortDirection::Ascending,
            };
        }
        self.reapply_filter_and_sort();
        cx.notify();
    }

    fn toggle_select_all_visible(&mut self, cx: &mut Context<Self>) {
        let all_selected = !self.filtered_indices.is_empty()
            && self
                .filtered_indices
                .iter()
                .all(|&idx| self.selected_ids.contains(&self.projects[idx].id));

        if all_selected {
            for &idx in &self.filtered_indices {
                self.selected_ids.remove(&self.projects[idx].id);
            }
        } else {
            for &idx in &self.filtered_indices {
                self.selected_ids.insert(self.projects[idx].id.clone());
            }
        }
        cx.notify();
    }

    fn request_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_cleaning || self.selected_ids.is_empty() {
            return;
        }
        let (count, bytes) = selected_stats(&self.projects, &self.selected_ids);
        let method = self.delete_method;
        let method_desc = match method {
            DeletionMethod::Trash => "mover para a Lixeira (recuperavel)",
            DeletionMethod::Permanent => "EXCLUIR PERMANENTEMENTE do disco",
        };
        let ok_text = match method {
            DeletionMethod::Trash => "Mover para Lixeira",
            DeletionMethod::Permanent => "Excluir permanentemente",
        };
        let desc = format!(
            "Deseja {method_desc} os artefatos de {count} projeto(s), liberando ate {}?",
            format_bytes(bytes)
        );
        let weak_view = cx.weak_entity();

        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak_view = weak_view.clone();
            let desc = desc.clone();
            alert
                .confirm()
                .centered()
                .title("Confirmar limpeza")
                .description(desc)
                .ok_text(ok_text)
                .ok_variant(ButtonVariant::Danger)
                .cancel_text("Cancelar")
                .on_ok(move |_, window, cx| {
                    let _ = weak_view.update(cx, |view, cx| {
                        view.start_clean(window, cx);
                    });
                    true
                })
        });
    }

    fn start_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let projects_to_clean: Vec<ProjectInfo> = self
            .projects
            .iter()
            .filter(|p| self.selected_ids.contains(&p.id))
            .cloned()
            .collect();

        if projects_to_clean.is_empty() {
            return;
        }

        let total_steps: usize = projects_to_clean.iter().map(|p| p.artifacts.len()).sum();
        let method = self.delete_method;
        self.is_cleaning = true;
        self.clean_step = (0, total_steps);
        self.clean_current_label = Some("Preparando limpeza...".to_string());

        let (tx, rx) = channel();
        thread::spawn(move || {
            clean_projects_threaded(projects_to_clean, method, tx);
        });

        let weak_view = cx.weak_entity();
        self._clean_poller = Some(window.spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let mut finished = false;
                let update_res = cx.update(|window, cx| {
                    let _ = weak_view.update(cx, |view, cx| {
                        let mut changed = false;
                        while let Ok(msg) = rx.try_recv() {
                            changed = true;
                            match msg {
                                CleanMessage::CleaningArtifact {
                                    project_name,
                                    artifact_name,
                                    current_step,
                                    total_steps,
                                    ..
                                } => {
                                    view.clean_step = (current_step, total_steps);
                                    view.clean_current_label =
                                        Some(format!("{project_name} / {artifact_name}"));
                                }
                                CleanMessage::ArtifactCleaned { project_id, result } => {
                                    if result.success {
                                        view.total_freed_bytes += result.bytes_freed;
                                        view.total_scanned_bytes = view
                                            .total_scanned_bytes
                                            .saturating_sub(result.bytes_freed);
                                        if let Some(proj) =
                                            view.projects.iter_mut().find(|p| p.id == project_id)
                                        {
                                            proj.artifacts
                                                .retain(|a| a.full_path != result.artifact_path);
                                            proj.recalculate_totals();
                                        }
                                    }
                                }
                                CleanMessage::Finished {
                                    total_freed,
                                    deleted_count,
                                    failed_count,
                                } => {
                                    view.is_cleaning = false;
                                    view.clean_current_label = None;
                                    view.projects.retain(|p| !p.artifacts.is_empty());
                                    view.selected_ids.clear();
                                    view.reapply_filter_and_sort();
                                    finished = true;

                                    if failed_count > 0 {
                                        window.push_notification(
                                            Notification::warning(format!(
                                                "Limpos {deleted_count} projeto(s) ({}), {failed_count} com falha.",
                                                format_bytes(total_freed)
                                            )),
                                            cx,
                                        );
                                    } else {
                                        window.push_notification(
                                            Notification::success(format!(
                                                "Limpeza concluida: {} liberados em {deleted_count} projeto(s).",
                                                format_bytes(total_freed)
                                            )),
                                            cx,
                                        );
                                    }
                                }
                            }
                        }
                        if changed {
                            cx.notify();
                        }
                    });
                });
                if update_res.is_err() || finished {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn sort_label(&self, field: SortField, base: &str) -> String {
        if self.sort_field == field {
            let arrow = match self.sort_direction {
                SortDirection::Ascending => " ^",
                SortDirection::Descending => " v",
            };
            format!("{base}{arrow}")
        } else {
            base.to_string()
        }
    }
}

impl Render for DevSweepView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (selected_count, selected_bytes) = selected_stats(&self.projects, &self.selected_ids);
        let all_visible_selected = !self.filtered_indices.is_empty()
            && self
                .filtered_indices
                .iter()
                .all(|&idx| self.selected_ids.contains(&self.projects[idx].id));

        let is_scanning = self.is_scanning;
        let is_cleaning = self.is_cleaning;
        let delete_method = self.delete_method;
        let eco_filter = self.ecosystem_filter;
        let row_count = self.filtered_indices.len();

        let p = palette(cx);
        let is_dark = cx.theme().is_dark();

        let subtitle = if is_cleaning {
            self.clean_current_label
                .clone()
                .unwrap_or_else(|| "Limpando artefatos selecionados...".to_string())
        } else if is_scanning {
            self.current_scanning_dir
                .as_ref()
                .map(|path| format!("Varrendo: {}", path.display()))
                .unwrap_or_else(|| "Varrendo diretorio...".to_string())
        } else {
            format!(
                "Ultima varredura em {:.2}s ({} projeto(s))",
                self.elapsed_scan_millis as f64 / 1000.0,
                self.projects.len()
            )
        };

        let path_bar = h_flex()
            .w_full()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .child(Input::new(&self.path_input).small()),
            )
            .child(
                Button::new("ds-pick-folder")
                    .small()
                    .secondary()
                    .label("Escolher pasta...")
                    .disabled(is_cleaning)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.pick_folder(window, cx);
                    })),
            )
            .child(if is_scanning {
                Button::new("ds-cancel-scan")
                    .small()
                    .warning()
                    .icon(IconName::Close)
                    .label("Cancelar")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cancel_scan(cx);
                    }))
            } else {
                Button::new("ds-start-scan")
                    .small()
                    .primary()
                    .icon(IconName::RefreshCw)
                    .label("Varrer")
                    .disabled(is_cleaning)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let raw = this.path_input.read(cx).value().trim().to_string();
                        if !raw.is_empty() {
                            this.root_path = PathBuf::from(raw);
                        }
                        this.start_scan(cx);
                    }))
            });

        let stats = h_flex()
            .w_full()
            .gap_3()
            .child(stat_card("Projetos", row_count.to_string(), p.brand, cx))
            .child(stat_card(
                "Espaco detectado",
                format_bytes(self.total_scanned_bytes),
                p.warning_text,
                cx,
            ))
            .child(stat_card(
                "Selecionado",
                format!("{selected_count} ({})", format_bytes(selected_bytes)),
                p.info_text,
                cx,
            ))
            .child(stat_card(
                "Liberado na sessao",
                format_bytes(self.total_freed_bytes),
                p.success_text,
                cx,
            ));

        let filter_bar = h_flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div().flex_1().min_w(px(200.)).child(
                    Input::new(&self.search_input)
                        .small()
                        .cleanable(true)
                        .prefix(IconName::Search),
                ),
            )
            .child(
                Button::new("ds-sort-size")
                    .xsmall()
                    .when(self.sort_field == SortField::Size, |b| b.primary())
                    .when(self.sort_field != SortField::Size, |b| b.ghost())
                    .label(self.sort_label(SortField::Size, "Tamanho"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(SortField::Size, cx))),
            )
            .child(
                Button::new("ds-sort-age")
                    .xsmall()
                    .when(self.sort_field == SortField::Age, |b| b.primary())
                    .when(self.sort_field != SortField::Age, |b| b.ghost())
                    .label(self.sort_label(SortField::Age, "Idade"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(SortField::Age, cx))),
            )
            .child(
                Button::new("ds-sort-name")
                    .xsmall()
                    .when(self.sort_field == SortField::Name, |b| b.primary())
                    .when(self.sort_field != SortField::Name, |b| b.ghost())
                    .label(self.sort_label(SortField::Name, "Nome"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(SortField::Name, cx))),
            )
            .child(
                Button::new("ds-sort-eco")
                    .xsmall()
                    .when(self.sort_field == SortField::Ecosystem, |b| b.primary())
                    .when(self.sort_field != SortField::Ecosystem, |b| b.ghost())
                    .label(self.sort_label(SortField::Ecosystem, "Ecossistema"))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.set_sort(SortField::Ecosystem, cx)),
                    ),
            )
            .child(
                Button::new("ds-toggle-method")
                    .small()
                    .when(delete_method == DeletionMethod::Trash, |b| b.secondary())
                    .when(delete_method == DeletionMethod::Permanent, |b| b.warning())
                    .label(match delete_method {
                        DeletionMethod::Trash => "Destino: Lixeira",
                        DeletionMethod::Permanent => "Destino: Permanente",
                    })
                    .disabled(is_cleaning)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.delete_method = match this.delete_method {
                            DeletionMethod::Trash => DeletionMethod::Permanent,
                            DeletionMethod::Permanent => DeletionMethod::Trash,
                        };
                        cx.notify();
                    })),
            )
            .child(
                Button::new("ds-clean")
                    .small()
                    .danger()
                    .icon(IconName::Delete)
                    .label("Limpar selecionados")
                    .disabled(is_cleaning || selected_count == 0)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.request_clean(window, cx);
                    })),
            );

        let mut eco_chips = Vec::with_capacity(ALL_ECOSYSTEMS.len() + 1);
        eco_chips.push(
            Button::new("ds-eco-all")
                .xsmall()
                .when(eco_filter.is_none(), |b| b.primary())
                .when(eco_filter.is_some(), |b| b.ghost())
                .label("Todos")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ecosystem_filter = None;
                    this.reapply_filter_and_sort();
                    cx.notify();
                })),
        );
        for (i, &eco) in ALL_ECOSYSTEMS.iter().enumerate() {
            let active = eco_filter == Some(eco);
            eco_chips.push(
                Button::new(("ds-eco", i))
                    .xsmall()
                    .when(active, |b| b.primary())
                    .when(!active, |b| b.ghost())
                    .label(eco.as_str())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ecosystem_filter = Some(eco);
                        this.reapply_filter_and_sort();
                        cx.notify();
                    })),
            );
        }

        let progress_bar = if is_cleaning {
            let (step, total) = self.clean_step;
            let pct = if total > 0 {
                (step as f32 / total as f32) * 100.0
            } else {
                0.0
            };
            Some(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(div().text_xs().text_color(p.text_secondary).child(format!(
                        "Limpando ({step}/{total}): {}",
                        self.clean_current_label.as_deref().unwrap_or("")
                    )))
                    .child(Progress::new("ds-clean-progress").value(pct)),
            )
        } else if is_scanning {
            Some(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(Progress::new("ds-scan-progress").loading(true)),
            )
        } else {
            None
        };

        let table_header = table_header_bar(
            vec![
                div()
                    .w(px(32.))
                    .child(
                        Checkbox::new("ds-select-all")
                            .checked(all_visible_selected)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_select_all_visible(cx);
                            })),
                    )
                    .into_any_element(),
                div().w(px(124.)).child("ECOSSISTEMA").into_any_element(),
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .child("PROJETO / CAMINHO")
                    .into_any_element(),
                div().w(px(160.)).child("ARTEFATOS").into_any_element(),
                div()
                    .w(px(90.))
                    .text_right()
                    .child("IDADE")
                    .into_any_element(),
                div()
                    .w(px(100.))
                    .text_right()
                    .child("TAMANHO")
                    .into_any_element(),
            ],
            cx,
        );

        let body = if row_count == 0 {
            if is_scanning {
                empty_state(
                    "Procurando artefatos de build...",
                    "Os projetos encontrados aparecerao aqui em tempo real.",
                    cx,
                )
                .into_any_element()
            } else {
                empty_state(
                    "Nenhum projeto com caches encontrado",
                    "Escolha outra pasta ou limpe os filtros de busca e ecossistema.",
                    cx,
                )
                .into_any_element()
            }
        } else {
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    uniform_list(
                        "ds-projects-list",
                        row_count,
                        cx.processor(|this, range: Range<usize>, _window, cx| {
                            let p = palette(cx);
                            let mono_font = cx.theme().mono_font_family.clone();

                            range
                                .filter_map(|row_ix| {
                                    let &proj_ix = this.filtered_indices.get(row_ix)?;
                                    let project = this.projects.get(proj_ix)?;
                                    let proj_id = project.id.clone();
                                    let is_selected = this.selected_ids.contains(&proj_id);
                                    let eco = project.ecosystem.as_str();
                                    let name = project.name.clone();
                                    let root_display =
                                        project.root_path.to_string_lossy().to_string();
                                    let artifacts_summary = project
                                        .artifacts
                                        .iter()
                                        .map(|a| a.name.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    let age = format_age(project.last_modified);
                                    let size_text = format_bytes(project.total_size_bytes);
                                    let row_bg = if row_ix % 2 == 1 {
                                        p.surface_subtle
                                    } else {
                                        p.surface
                                    };

                                    Some(
                                        h_flex()
                                            .w_full()
                                            .h(px(54.))
                                            .items_center()
                                            .gap_2()
                                            .px_3()
                                            .bg(row_bg)
                                            .hover(|s| s.bg(p.surface_hover))
                                            .border_b_1()
                                            .border_color(p.border_subtle)
                                            .child(
                                                div().w(px(32.)).child(
                                                    Checkbox::new(("ds-row-chk", row_ix))
                                                        .checked(is_selected)
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                if this
                                                                    .selected_ids
                                                                    .contains(&proj_id)
                                                                {
                                                                    this.selected_ids
                                                                        .remove(&proj_id);
                                                                } else {
                                                                    this.selected_ids
                                                                        .insert(proj_id.clone());
                                                                }
                                                                cx.notify();
                                                            },
                                                        )),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .w(px(124.))
                                                    .child(pill_badge(eco, p.badge_info)),
                                            )
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .min_w(px(220.))
                                                    .overflow_hidden()
                                                    .child(
                                                        div()
                                                            .truncate()
                                                            .text_sm()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(p.text_primary)
                                                            .child(name),
                                                    )
                                                    .child(
                                                        div()
                                                            .truncate()
                                                            .text_xs()
                                                            .text_color(p.text_muted)
                                                            .child(root_display),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .w(px(160.))
                                                    .truncate()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child(artifacts_summary),
                                            )
                                            .child(
                                                div()
                                                    .w(px(90.))
                                                    .text_right()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child(age),
                                            )
                                            .child(
                                                div()
                                                    .w(px(100.))
                                                    .text_right()
                                                    .font_family(mono_font.clone())
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.warning_text)
                                                    .child(size_text),
                                            ),
                                    )
                                })
                                .collect()
                        }),
                    )
                    .size_full()
                    .track_scroll(&self.scroll_handle),
                )
                .vertical_scrollbar(&self.scroll_handle)
                .into_any_element()
        };

        v_flex()
            .size_full()
            .p_5()
            .gap_3()
            .child(page_header("DevSweep", subtitle, None, cx))
            .child(path_bar)
            .child(stats)
            .child(filter_bar)
            .child(h_flex().w_full().flex_wrap().gap_1().children(eco_chips))
            .when_some(progress_bar, |this, bar| this.child(bar))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .rounded_lg()
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.border)
                    .when(!is_dark, |box_| box_.shadow_xs())
                    .overflow_hidden()
                    .child(table_header)
                    .child(body),
            )
    }
}
