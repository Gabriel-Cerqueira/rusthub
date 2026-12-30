//! View GPUI do TempGuard com lista virtualizada (`uniform_list`) e painel recolhível.

use crate::cleaner::{TempCleanMessage, TempCleanOutcome, clean_entries};
use crate::domain::{
    ALL_CATEGORIES, EntryStatus, LocationAccess, TempCategory, TempEntry, TempLocation,
};
use crate::gui::state::{TempSortDirection, TempSortField, compute_stats, filter_and_sort_entries};
use crate::locations::{DefaultLocationProvider, LocationProvider};
use crate::scanner::{TempScanMessage, scan_locations};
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
    ParentElement as _, Render, Styled as _, Subscription, Task, UniformListScrollHandle, Window,
    div, px, uniform_list,
};
use rusthub_core::format::{format_age, format_bytes};
use rusthub_fs::DeleteMethod;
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

const POLL_INTERVAL: Duration = Duration::from_millis(120);

/// Painel interativo do TempGuard com renderização virtualizada e alto contraste.
pub struct TempGuardView {
    locations: Vec<TempLocation>,
    selected_categories: HashSet<TempCategory>,
    categories_expanded: bool,
    entries: Vec<TempEntry>,
    filtered_indices: Vec<usize>,
    selected_paths: HashSet<PathBuf>,
    search_input: Entity<InputState>,
    search_query: String,
    sort_field: TempSortField,
    sort_direction: TempSortDirection,
    scroll_handle: UniformListScrollHandle,
    delete_method: DeleteMethod,
    is_scanning: bool,
    scanning_label: Option<String>,
    scan_cancel: Arc<AtomicBool>,
    is_cleaning: bool,
    clean_step: (usize, usize),
    clean_current_label: Option<String>,
    total_scanned_bytes: u64,
    total_freed_bytes: u64,
    elapsed_scan_millis: u128,
    _search_sub: Subscription,
    _scan_poller: Option<Task<()>>,
    _clean_poller: Option<Task<()>>,
}

impl TempGuardView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let locations = DefaultLocationProvider::default().resolve_locations();
        let selected_categories: HashSet<TempCategory> = ALL_CATEGORIES
            .iter()
            .copied()
            .filter(|cat| cat.meta().default_selected)
            .collect();

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filtrar por nome, caminho ou categoria...")
        });
        let search_sub = cx.subscribe(&search_input, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = input.read(cx).value().to_string();
                this.reapply_filter_and_sort();
                cx.notify();
            }
        });

        Self {
            locations,
            selected_categories,
            categories_expanded: true,
            entries: Vec::new(),
            filtered_indices: Vec::new(),
            selected_paths: HashSet::new(),
            search_input,
            search_query: String::new(),
            sort_field: TempSortField::Size,
            sort_direction: TempSortDirection::Descending,
            scroll_handle: UniformListScrollHandle::new(),
            delete_method: DeleteMethod::Trash,
            is_scanning: false,
            scanning_label: None,
            scan_cancel: Arc::new(AtomicBool::new(false)),
            is_cleaning: false,
            clean_step: (0, 0),
            clean_current_label: None,
            total_scanned_bytes: 0,
            total_freed_bytes: 0,
            elapsed_scan_millis: 0,
            _search_sub: search_sub,
            _scan_poller: None,
            _clean_poller: None,
        }
    }

    fn reapply_filter_and_sort(&mut self) {
        self.filtered_indices = filter_and_sort_entries(
            &self.entries,
            &self.search_query,
            self.sort_field,
            self.sort_direction,
        );
    }

    fn set_sort(&mut self, field: TempSortField, cx: &mut Context<Self>) {
        if self.sort_field == field {
            self.sort_direction = match self.sort_direction {
                TempSortDirection::Ascending => TempSortDirection::Descending,
                TempSortDirection::Descending => TempSortDirection::Ascending,
            };
        } else {
            self.sort_field = field;
            self.sort_direction = match field {
                TempSortField::Size | TempSortField::Age => TempSortDirection::Descending,
                TempSortField::Name | TempSortField::Category => TempSortDirection::Ascending,
            };
        }
        self.reapply_filter_and_sort();
        cx.notify();
    }

    fn sort_label(&self, field: TempSortField, base: &str) -> String {
        if self.sort_field == field {
            let arrow = match self.sort_direction {
                TempSortDirection::Ascending => " ^",
                TempSortDirection::Descending => " v",
            };
            format!("{base}{arrow}")
        } else {
            base.to_string()
        }
    }

    fn category_access_summary(&self, category: TempCategory) -> LocationAccess {
        let mut saw_admin = false;
        let mut saw_accessible = false;
        for loc in &self.locations {
            if loc.category != category {
                continue;
            }
            match loc.access {
                LocationAccess::Accessible => saw_accessible = true,
                LocationAccess::RequiresAdmin => saw_admin = true,
                LocationAccess::Missing => {}
            }
        }
        if saw_accessible {
            LocationAccess::Accessible
        } else if saw_admin {
            LocationAccess::RequiresAdmin
        } else {
            LocationAccess::Missing
        }
    }

    fn toggle_select_all_visible_cleanable(&mut self, cx: &mut Context<Self>) {
        let cleanable_paths: Vec<PathBuf> = self
            .filtered_indices
            .iter()
            .filter_map(|&idx| self.entries.get(idx))
            .filter(|e| e.status == EntryStatus::Cleanable)
            .map(|e| e.path.clone())
            .collect();

        let all_selected = !cleanable_paths.is_empty()
            && cleanable_paths
                .iter()
                .all(|path| self.selected_paths.contains(path));

        if all_selected {
            for path in &cleanable_paths {
                self.selected_paths.remove(path);
            }
        } else {
            for path in cleanable_paths {
                self.selected_paths.insert(path);
            }
        }
        cx.notify();
    }

    fn start_scan(&mut self, cx: &mut Context<Self>) {
        if self.is_cleaning {
            return;
        }
        if self.is_scanning {
            self.scan_cancel.store(true, Ordering::Relaxed);
        }

        let target_locations: Vec<TempLocation> = self
            .locations
            .iter()
            .filter(|loc| self.selected_categories.contains(&loc.category))
            .cloned()
            .collect();

        self.categories_expanded = false;
        self.entries.clear();
        self.filtered_indices.clear();
        self.selected_paths.clear();
        self.total_scanned_bytes = 0;
        self.elapsed_scan_millis = 0;
        self.scanning_label = Some("Preparando varredura...".to_string());
        self.is_scanning = true;

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.scan_cancel = Arc::clone(&cancel_flag);
        let (tx, rx) = channel();

        thread::spawn(move || {
            scan_locations(target_locations, tx, cancel_flag);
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
                            TempScanMessage::Started { total_locations } => {
                                view.scanning_label =
                                    Some(format!("Verificando {total_locations} local(is)..."));
                            }
                            TempScanMessage::ScanningLocation { label, .. } => {
                                view.scanning_label = Some(format!("Varrendo: {label}"));
                            }
                            TempScanMessage::EntryFound(entry) => {
                                let entry = *entry;
                                view.total_scanned_bytes += entry.size_bytes;
                                if entry.status == EntryStatus::Cleanable {
                                    view.selected_paths.insert(entry.path.clone());
                                }
                                view.entries.push(entry);
                                needs_resort = true;
                            }
                            TempScanMessage::Finished {
                                total_bytes,
                                elapsed_millis,
                                ..
                            } => {
                                view.is_scanning = false;
                                view.scanning_label = None;
                                view.total_scanned_bytes = total_bytes;
                                view.elapsed_scan_millis = elapsed_millis;
                                needs_resort = true;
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

    fn request_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_cleaning || self.selected_paths.is_empty() {
            return;
        }
        let stats = compute_stats(&self.entries, &self.filtered_indices, &self.selected_paths);
        if stats.selected_count == 0 {
            return;
        }

        let method = self.delete_method;
        let method_desc = match method {
            DeleteMethod::Trash => "mover para a Lixeira (recuperavel)",
            DeleteMethod::Permanent => "EXCLUIR PERMANENTEMENTE",
        };
        let ok_text = match method {
            DeleteMethod::Trash => "Mover para Lixeira",
            DeleteMethod::Permanent => "Excluir permanentemente",
        };
        let desc = format!(
            "Deseja {method_desc} {} item(ns) temporario(s), liberando ate {}?",
            stats.selected_count,
            format_bytes(stats.selected_bytes)
        );
        let weak_view = cx.weak_entity();

        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak_view = weak_view.clone();
            let desc = desc.clone();
            alert
                .confirm()
                .centered()
                .title("Confirmar limpeza de temporarios")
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
        let to_clean: Vec<TempEntry> = self
            .entries
            .iter()
            .filter(|e| e.status == EntryStatus::Cleanable && self.selected_paths.contains(&e.path))
            .cloned()
            .collect();

        if to_clean.is_empty() {
            return;
        }

        let total_steps = to_clean.len();
        let method = self.delete_method;
        self.is_cleaning = true;
        self.clean_step = (0, total_steps);
        self.clean_current_label = Some("Preparando limpeza...".to_string());

        let (tx, rx) = channel();
        thread::spawn(move || {
            clean_entries(to_clean, method, tx);
        });

        let weak_view = cx.weak_entity();
        self._clean_poller = Some(window.spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let mut finished = false;
                let update_res = cx.update(|window, cx| {
                    let _ = weak_view.update(cx, |view, cx| {
                        let mut changed = false;
                        let mut removed_any = false;
                        while let Ok(msg) = rx.try_recv() {
                            changed = true;
                            match msg {
                                TempCleanMessage::CleaningEntry {
                                    name,
                                    current_step,
                                    total_steps,
                                } => {
                                    view.clean_step = (current_step, total_steps);
                                    view.clean_current_label = Some(name);
                                }
                                TempCleanMessage::EntryProcessed(result) => {
                                    match result.outcome {
                                        TempCleanOutcome::Deleted => {
                                            view.total_freed_bytes += result.bytes_freed;
                                            view.total_scanned_bytes = view
                                                .total_scanned_bytes
                                                .saturating_sub(result.bytes_freed);
                                            view.selected_paths.remove(&result.path);
                                            view.entries.retain(|e| e.path != result.path);
                                            removed_any = true;
                                        }
                                        TempCleanOutcome::InUse => {
                                            if let Some(item) = view
                                                .entries
                                                .iter_mut()
                                                .find(|e| e.path == result.path)
                                            {
                                                item.status = EntryStatus::InUse;
                                            }
                                            view.selected_paths.remove(&result.path);
                                        }
                                        TempCleanOutcome::PermissionDenied => {
                                            if let Some(item) = view
                                                .entries
                                                .iter_mut()
                                                .find(|e| e.path == result.path)
                                            {
                                                item.status = EntryStatus::PermissionDenied;
                                            }
                                            view.selected_paths.remove(&result.path);
                                        }
                                        TempCleanOutcome::SkippedProtected => {
                                            view.selected_paths.remove(&result.path);
                                        }
                                        TempCleanOutcome::Failed(_) => {}
                                    }
                                }
                                TempCleanMessage::Finished {
                                    total_freed,
                                    deleted_count,
                                    skipped_in_use,
                                    failed_count,
                                } => {
                                    view.is_cleaning = false;
                                    view.clean_current_label = None;
                                    finished = true;

                                    if failed_count > 0 || skipped_in_use > 0 {
                                        window.push_notification(
                                            Notification::warning(format!(
                                                "Removidos {deleted_count} item(ns) ({}). Em uso: {skipped_in_use}, falhas: {failed_count}.",
                                                format_bytes(total_freed)
                                            )),
                                            cx,
                                        );
                                    } else {
                                        window.push_notification(
                                            Notification::success(format!(
                                                "Limpeza concluida: {} liberados ({deleted_count} item(ns)).",
                                                format_bytes(total_freed)
                                            )),
                                            cx,
                                        );
                                    }
                                }
                            }
                        }
                        if removed_any {
                            view.reapply_filter_and_sort();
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

    fn render_categories_section(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette(cx);
        let is_dark = cx.theme().is_dark();

        if !self.categories_expanded {
            let active_pills: Vec<_> = ALL_CATEGORIES
                .iter()
                .copied()
                .filter(|cat| self.selected_categories.contains(cat))
                .map(|cat| pill_badge(cat.label(), p.badge_brand))
                .collect();

            return h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .px_3()
                .py_2()
                .rounded_lg()
                .bg(p.surface)
                .border_1()
                .border_color(p.border_subtle)
                .child(
                    h_flex()
                        .flex_1()
                        .flex_wrap()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_secondary)
                                .pr_1()
                                .child("Categorias ativas:"),
                        )
                        .children(active_pills),
                )
                .child(
                    Button::new("tg-expand-cats")
                        .xsmall()
                        .secondary()
                        .label("Editar categorias")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.categories_expanded = true;
                            cx.notify();
                        })),
                )
                .into_any_element();
        }

        let cards: Vec<_> = ALL_CATEGORIES
            .iter()
            .enumerate()
            .map(|(idx, &cat)| {
                let meta = cat.meta();
                let checked = self.selected_categories.contains(&cat);
                let access = self.category_access_summary(cat);
                let access_badge = match access {
                    LocationAccess::Accessible => pill_badge("Acessivel", p.badge_success),
                    LocationAccess::RequiresAdmin => pill_badge("Requer Admin", p.badge_warning),
                    LocationAccess::Missing => pill_badge("Ausente", p.badge_neutral),
                };

                v_flex()
                    .w_full()
                    .h(px(118.))
                    .p_3()
                    .gap_1()
                    .justify_between()
                    .rounded_lg()
                    .bg(p.surface)
                    .border_1()
                    .border_color(if checked { p.brand } else { p.border_subtle })
                    .when(!is_dark, |card| card.shadow_xs())
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        Checkbox::new(("tg-cat", idx))
                                            .label(meta.label)
                                            .checked(checked)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if this.selected_categories.contains(&cat) {
                                                    this.selected_categories.remove(&cat);
                                                } else {
                                                    this.selected_categories.insert(cat);
                                                }
                                                cx.notify();
                                            })),
                                    )
                                    .when(meta.requires_admin, |row| {
                                        row.child(pill_badge("Admin", p.badge_warning))
                                    }),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child(meta.description),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(access_badge)
                            .when_some(meta.impact_note, |row, note| {
                                row.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .text_color(p.warning_text)
                                        .child(note),
                                )
                            }),
                    )
            })
            .collect();

        div()
            .w_full()
            .grid()
            .grid_cols(4)
            .gap_2()
            .children(cards)
            .into_any_element()
    }
}

impl Render for TempGuardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stats = compute_stats(&self.entries, &self.filtered_indices, &self.selected_paths);
        let all_cleanable_selected =
            stats.cleanable_count > 0 && stats.selected_count == stats.cleanable_count;
        let is_scanning = self.is_scanning;
        let is_cleaning = self.is_cleaning;
        let delete_method = self.delete_method;
        let selected_cat_count = self.selected_categories.len();
        let categories_expanded = self.categories_expanded;
        let row_count = self.filtered_indices.len();

        let p = palette(cx);
        let is_dark = cx.theme().is_dark();

        let subtitle = if is_cleaning {
            format!(
                "Limpando: {}",
                self.clean_current_label.as_deref().unwrap_or("")
            )
        } else if is_scanning {
            self.scanning_label
                .clone()
                .unwrap_or_else(|| "Varrendo categorias...".to_string())
        } else if self.elapsed_scan_millis > 0 {
            format!(
                "Ultima varredura em {:.2}s ({} item(ns))",
                self.elapsed_scan_millis as f64 / 1000.0,
                self.entries.len()
            )
        } else {
            "Selecione as categorias desejadas e clique em Varrer categorias.".to_string()
        };

        let header = page_header(
            "TempGuard",
            subtitle,
            Some(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("tg-toggle-cats")
                            .small()
                            .ghost()
                            .label(format!(
                                "Categorias ({selected_cat_count}/{})",
                                ALL_CATEGORIES.len()
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.categories_expanded = !this.categories_expanded;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("tg-toggle-method")
                            .small()
                            .when(delete_method == DeleteMethod::Trash, |b| b.secondary())
                            .when(delete_method == DeleteMethod::Permanent, |b| b.warning())
                            .label(match delete_method {
                                DeleteMethod::Trash => "Destino: Lixeira",
                                DeleteMethod::Permanent => "Destino: Permanente",
                            })
                            .disabled(is_cleaning)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.delete_method = match this.delete_method {
                                    DeleteMethod::Trash => DeleteMethod::Permanent,
                                    DeleteMethod::Permanent => DeleteMethod::Trash,
                                };
                                cx.notify();
                            })),
                    )
                    .child(if is_scanning {
                        Button::new("tg-cancel-scan")
                            .small()
                            .warning()
                            .icon(IconName::Close)
                            .label("Cancelar")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.cancel_scan(cx);
                            }))
                    } else {
                        Button::new("tg-scan")
                            .small()
                            .primary()
                            .icon(IconName::RefreshCw)
                            .label("Varrer categorias")
                            .disabled(is_cleaning || selected_cat_count == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.start_scan(cx);
                            }))
                    })
                    .child(
                        Button::new("tg-clean")
                            .small()
                            .danger()
                            .icon(IconName::Delete)
                            .label("Limpar selecionados")
                            .disabled(is_cleaning || stats.selected_count == 0)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request_clean(window, cx);
                            })),
                    )
                    .into_any_element(),
            ),
            cx,
        );

        let categories_section = self.render_categories_section(cx);

        let stats_cards = h_flex()
            .w_full()
            .gap_3()
            .child(stat_card(
                "Itens encontrados",
                stats.visible_count.to_string(),
                p.brand,
                cx,
            ))
            .child(stat_card(
                "Espaco total",
                format_bytes(self.total_scanned_bytes),
                p.warning_text,
                cx,
            ))
            .child(stat_card(
                "Selecionado",
                format!(
                    "{} ({})",
                    stats.selected_count,
                    format_bytes(stats.selected_bytes)
                ),
                p.info_text,
                cx,
            ))
            .child(stat_card(
                "Liberado na sessao",
                format_bytes(self.total_freed_bytes),
                p.success_text,
                cx,
            ));

        let toolbar = h_flex()
            .w_full()
            .items_center()
            .gap_2()
            .child(
                div().flex_1().min_w(px(220.)).child(
                    Input::new(&self.search_input)
                        .small()
                        .cleanable(true)
                        .prefix(IconName::Search),
                ),
            )
            .child(
                Button::new("tg-sort-size")
                    .xsmall()
                    .when(self.sort_field == TempSortField::Size, |b| b.primary())
                    .when(self.sort_field != TempSortField::Size, |b| b.ghost())
                    .label(self.sort_label(TempSortField::Size, "Tamanho"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(TempSortField::Size, cx))),
            )
            .child(
                Button::new("tg-sort-name")
                    .xsmall()
                    .when(self.sort_field == TempSortField::Name, |b| b.primary())
                    .when(self.sort_field != TempSortField::Name, |b| b.ghost())
                    .label(self.sort_label(TempSortField::Name, "Nome"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(TempSortField::Name, cx))),
            )
            .child(
                Button::new("tg-sort-age")
                    .xsmall()
                    .when(self.sort_field == TempSortField::Age, |b| b.primary())
                    .when(self.sort_field != TempSortField::Age, |b| b.ghost())
                    .label(self.sort_label(TempSortField::Age, "Idade"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_sort(TempSortField::Age, cx))),
            )
            .child(
                Button::new("tg-sort-cat")
                    .xsmall()
                    .when(self.sort_field == TempSortField::Category, |b| b.primary())
                    .when(self.sort_field != TempSortField::Category, |b| b.ghost())
                    .label(self.sort_label(TempSortField::Category, "Categoria"))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.set_sort(TempSortField::Category, cx)),
                    ),
            );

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
                    .child(Progress::new("tg-clean-progress").value(pct)),
            )
        } else if is_scanning {
            Some(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(Progress::new("tg-scan-progress").loading(true)),
            )
        } else {
            None
        };

        let table_header = table_header_bar(
            vec![
                div()
                    .w(px(32.))
                    .child(
                        Checkbox::new("tg-select-all")
                            .checked(all_cleanable_selected)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_select_all_visible_cleanable(cx);
                            })),
                    )
                    .into_any_element(),
                div().w(px(150.)).child("CATEGORIA").into_any_element(),
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .child("ITEM / CAMINHO")
                    .into_any_element(),
                div()
                    .w(px(76.))
                    .text_right()
                    .child("ARQUIVOS")
                    .into_any_element(),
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
                div().w(px(116.)).pl_2().child("STATUS").into_any_element(),
            ],
            cx,
        );

        let body = if row_count == 0 {
            if is_scanning {
                empty_state(
                    "Analisando locais temporarios...",
                    "Os itens encontrados aparecerao aqui em tempo real.",
                    cx,
                )
                .into_any_element()
            } else if !self.search_query.trim().is_empty() && !self.entries.is_empty() {
                empty_state(
                    "Nenhum item corresponde a busca",
                    "Limpe o campo de busca para visualizar todos os itens encontrados.",
                    cx,
                )
                .into_any_element()
            } else {
                empty_state(
                    "Nenhum item listado",
                    if categories_expanded {
                        "Marque as categorias acima e clique em 'Varrer categorias'."
                    } else {
                        "Clique em 'Editar categorias' ou em 'Varrer categorias' para analisar o disco."
                    },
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
                        "tg-entries-list",
                        row_count,
                        cx.processor(|this, range: Range<usize>, _window, cx| {
                            let p = palette(cx);
                            let mono_font = cx.theme().mono_font_family.clone();

                            range
                                .filter_map(|row_ix| {
                                    let &entry_ix = this.filtered_indices.get(row_ix)?;
                                    let entry = this.entries.get(entry_ix)?;
                                    let path = entry.path.clone();
                                    let is_cleanable = entry.status == EntryStatus::Cleanable;
                                    let checked =
                                        is_cleanable && this.selected_paths.contains(&path);
                                    let cat_label = entry.category.label();
                                    let name = entry.name.clone();
                                    let path_display = entry.path.to_string_lossy().to_string();
                                    let files_text = entry.file_count.to_string();
                                    let age = format_age(entry.last_modified);
                                    let size_text = format_bytes(entry.size_bytes);
                                    let status_badge = match entry.status {
                                        EntryStatus::Cleanable => {
                                            pill_badge("Limpavel", p.badge_success)
                                        }
                                        EntryStatus::ProtectedReparsePoint => {
                                            pill_badge("Protegido", p.badge_info)
                                        }
                                        EntryStatus::InUse => pill_badge("Em uso", p.badge_warning),
                                        EntryStatus::PermissionDenied => {
                                            pill_badge("Sem permissao", p.badge_danger)
                                        }
                                    };
                                    let row_bg = if row_ix % 2 == 1 {
                                        p.surface_subtle
                                    } else {
                                        p.surface
                                    };

                                    Some(
                                        h_flex()
                                            .w_full()
                                            .h(px(52.))
                                            .items_center()
                                            .gap_2()
                                            .px_3()
                                            .bg(row_bg)
                                            .hover(|s| s.bg(p.surface_hover))
                                            .border_b_1()
                                            .border_color(p.border_subtle)
                                            .child(
                                                div().w(px(32.)).child(
                                                    Checkbox::new(("tg-row-chk", row_ix))
                                                        .checked(checked)
                                                        .disabled(!is_cleanable)
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                if this
                                                                    .selected_paths
                                                                    .contains(&path)
                                                                {
                                                                    this.selected_paths
                                                                        .remove(&path);
                                                                } else {
                                                                    this.selected_paths
                                                                        .insert(path.clone());
                                                                }
                                                                cx.notify();
                                                            },
                                                        )),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .w(px(150.))
                                                    .child(pill_badge(cat_label, p.badge_neutral)),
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
                                                            .child(path_display),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .w(px(76.))
                                                    .text_right()
                                                    .font_family(mono_font.clone())
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child(files_text),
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
                                            )
                                            .child(div().w(px(116.)).pl_2().child(status_badge)),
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
            .child(header)
            .child(categories_section)
            .child(stats_cards)
            .child(toolbar)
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
