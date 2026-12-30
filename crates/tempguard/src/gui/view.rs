//! View GPUI principal do TempGuard para visualização e limpeza segura de temporários.

use crate::cleaner::{TempCleanMessage, TempCleanOutcome, clean_entries};
use crate::domain::{
    ALL_CATEGORIES, EntryStatus, LocationAccess, TempCategory, TempEntry, TempLocation,
};
use crate::locations::{DefaultLocationProvider, LocationProvider};
use crate::scanner::{TempScanMessage, scan_locations};
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Task, Window, div, px,
};
use rusthub_core::format::{format_age, format_bytes};
use rusthub_fs::DeleteMethod;
use rusthub_gpui::components::{empty_state, page_header, stat_card, table_header_bar};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_millis(80);

/// Painel interativo do TempGuard renderizado dentro do Hub GPUI.
pub struct TempGuardView {
    locations: Vec<TempLocation>,
    selected_categories: HashSet<TempCategory>,
    entries: Vec<TempEntry>,
    selected_paths: HashSet<PathBuf>,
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
    _scan_poller: Option<Task<()>>,
    _clean_poller: Option<Task<()>>,
}

impl TempGuardView {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        let locations = DefaultLocationProvider::default().resolve_locations();
        let selected_categories: HashSet<TempCategory> = ALL_CATEGORIES
            .iter()
            .copied()
            .filter(|cat| cat.meta().default_selected)
            .collect();

        Self {
            locations,
            selected_categories,
            entries: Vec::new(),
            selected_paths: HashSet::new(),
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
            _scan_poller: None,
            _clean_poller: None,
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

    fn selected_stats(&self) -> (usize, u64) {
        let mut count = 0usize;
        let mut bytes = 0u64;
        for entry in &self.entries {
            if entry.status == EntryStatus::Cleanable && self.selected_paths.contains(&entry.path) {
                count += 1;
                bytes += entry.size_bytes;
            }
        }
        (count, bytes)
    }

    fn toggle_select_all_cleanable(&mut self, cx: &mut Context<Self>) {
        let cleanable_paths: Vec<PathBuf> = self
            .entries
            .iter()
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

        self.entries.clear();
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
                                view.entries
                                    .sort_by_key(|a| std::cmp::Reverse(a.size_bytes));
                                finished = true;
                            }
                        }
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
        let (count, bytes) = self.selected_stats();
        if count == 0 {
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
            "Deseja {method_desc} {count} item(ns) temporario(s), liberando ate {}?",
            format_bytes(bytes)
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
                                        }
                                        TempCleanOutcome::InUse => {
                                            if let Some(item) =
                                                view.entries.iter_mut().find(|e| e.path == result.path)
                                            {
                                                item.status = EntryStatus::InUse;
                                            }
                                            view.selected_paths.remove(&result.path);
                                        }
                                        TempCleanOutcome::PermissionDenied => {
                                            if let Some(item) =
                                                view.entries.iter_mut().find(|e| e.path == result.path)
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
}

impl Render for TempGuardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (selected_count, selected_bytes) = self.selected_stats();
        let cleanable_count = self
            .entries
            .iter()
            .filter(|e| e.status == EntryStatus::Cleanable)
            .count();
        let all_cleanable_selected = cleanable_count > 0 && selected_count == cleanable_count;
        let is_scanning = self.is_scanning;
        let is_cleaning = self.is_cleaning;
        let delete_method = self.delete_method;

        let primary_color = cx.theme().primary;
        let warning_color = cx.theme().warning;
        let success_color = cx.theme().success;
        let info_color = cx.theme().info;
        let border_color = cx.theme().border;
        let secondary_bg = cx.theme().secondary;
        let muted_fg = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;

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
                            .disabled(is_cleaning || self.selected_categories.is_empty())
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
                            .disabled(is_cleaning || selected_count == 0)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request_clean(window, cx);
                            })),
                    )
                    .into_any_element(),
            ),
            cx,
        );

        let category_cards: Vec<_> = ALL_CATEGORIES
            .iter()
            .enumerate()
            .map(|(idx, &cat)| {
                let meta = cat.meta();
                let checked = self.selected_categories.contains(&cat);
                let access = self.category_access_summary(cat);
                let access_tag = match access {
                    LocationAccess::Accessible => {
                        Tag::success().small().outline().child("Acessivel")
                    }
                    LocationAccess::RequiresAdmin => Tag::warning().small().child("Requer Admin"),
                    LocationAccess::Missing => Tag::secondary().small().outline().child("Ausente"),
                };

                v_flex()
                    .w(px(230.))
                    .p_3()
                    .gap_1()
                    .rounded_md()
                    .bg(if checked {
                        secondary_bg
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .border_1()
                    .border_color(if checked {
                        primary_color.opacity(0.6)
                    } else {
                        border_color
                    })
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
                                row.child(Tag::warning().small().child("Admin"))
                            }),
                    )
                    .child(div().text_xs().text_color(muted_fg).child(meta.description))
                    .when_some(meta.impact_note, |col, note| {
                        col.child(div().text_xs().text_color(warning_color).child(note))
                    })
                    .child(div().pt_1().child(access_tag))
            })
            .collect();

        let stats = h_flex()
            .w_full()
            .gap_3()
            .child(stat_card(
                "Itens encontrados",
                self.entries.len().to_string(),
                primary_color,
                cx,
            ))
            .child(stat_card(
                "Espaco total",
                format_bytes(self.total_scanned_bytes),
                warning_color,
                cx,
            ))
            .child(stat_card(
                "Selecionado",
                format!("{selected_count} ({})", format_bytes(selected_bytes)),
                info_color,
                cx,
            ))
            .child(stat_card(
                "Liberado na sessao",
                format_bytes(self.total_freed_bytes),
                success_color,
                cx,
            ));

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
                    .child(div().text_xs().text_color(muted_fg).child(format!(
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
                                this.toggle_select_all_cleanable(cx);
                            })),
                    )
                    .into_any_element(),
                div().w(px(145.)).child("CATEGORIA").into_any_element(),
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .child("ITEM / CAMINHO")
                    .into_any_element(),
                div().w(px(74.)).child("ARQUIVOS").into_any_element(),
                div().w(px(90.)).child("IDADE").into_any_element(),
                div().w(px(96.)).child("TAMANHO").into_any_element(),
                div().w(px(110.)).child("STATUS").into_any_element(),
            ],
            cx,
        );

        let rows: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .map(|(row_ix, entry)| {
                let path = entry.path.clone();
                let is_cleanable = entry.status == EntryStatus::Cleanable;
                let checked = is_cleanable && self.selected_paths.contains(&path);
                let cat_label = entry.category.label();
                let name = entry.name.clone();
                let path_display = entry.path.to_string_lossy().to_string();
                let files_text = entry.file_count.to_string();
                let age = format_age(entry.last_modified);
                let size_text = format_bytes(entry.size_bytes);
                let status_tag = match entry.status {
                    EntryStatus::Cleanable => Tag::success().small().outline().child("Limpavel"),
                    EntryStatus::ProtectedReparsePoint => Tag::info().small().child("Protegido"),
                    EntryStatus::InUse => Tag::warning().small().child("Em uso"),
                    EntryStatus::PermissionDenied => Tag::danger().small().child("Sem permissao"),
                };
                let row_bg = if row_ix % 2 == 1 {
                    secondary_bg.opacity(0.45)
                } else {
                    gpui_kit::transparent_black()
                };

                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .bg(row_bg)
                    .border_b_1()
                    .border_color(border_color.opacity(0.6))
                    .child(
                        div().w(px(32.)).child(
                            Checkbox::new(("tg-row-chk", row_ix))
                                .checked(checked)
                                .disabled(!is_cleanable)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.selected_paths.contains(&path) {
                                        this.selected_paths.remove(&path);
                                    } else {
                                        this.selected_paths.insert(path.clone());
                                    }
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        div()
                            .w(px(145.))
                            .child(Tag::secondary().small().child(cat_label)),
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
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(path_display),
                            ),
                    )
                    .child(
                        div()
                            .w(px(74.))
                            .text_xs()
                            .text_color(muted_fg)
                            .child(files_text),
                    )
                    .child(div().w(px(90.)).text_xs().text_color(muted_fg).child(age))
                    .child(
                        div()
                            .w(px(96.))
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(warning_color)
                            .child(size_text),
                    )
                    .child(div().w(px(110.)).child(status_tag))
            })
            .collect();

        let body = if rows.is_empty() {
            if is_scanning {
                empty_state(
                    "Analisando locais temporarios...",
                    "Os itens encontrados aparecerao aqui em tempo real.",
                    cx,
                )
                .into_any_element()
            } else {
                empty_state(
                    "Nenhum item listado",
                    "Marque as categorias acima e clique em 'Varrer categorias'.",
                    cx,
                )
                .into_any_element()
            }
        } else {
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scrollbar()
                .child(v_flex().w_full().children(rows))
                .into_any_element()
        };

        v_flex()
            .size_full()
            .p_5()
            .gap_3()
            .child(header)
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap_2()
                    .children(category_cards),
            )
            .child(stats)
            .when_some(progress_bar, |this, bar| this.child(bar))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .rounded_lg()
                    .border_1()
                    .border_color(border_color)
                    .overflow_hidden()
                    .child(table_header)
                    .child(body),
            )
    }
}
