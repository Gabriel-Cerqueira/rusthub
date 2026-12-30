//! View GPUI principal do PortGuard com scan assíncrono em background.

use crate::domain::{PortEntry, PortState};
use crate::gui::state::{compute_metrics, filter_ports};
use crate::platform::{
    DefaultPortScanner, DefaultProcessController, PortScanner, ProcessController,
};
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Task, Window, div, px,
};
use rusthub_core::format::format_bytes;
use rusthub_gpui::components::{empty_state, page_header, stat_card, table_header_bar};
use std::time::{Duration, Instant};

const AUTO_REFRESH_INTERVAL: Duration = Duration::from_secs(3);

/// Painel interativo do PortGuard renderizado dentro do Hub GPUI.
pub struct PortGuardView {
    raw_ports: Vec<PortEntry>,
    filtered_indices: Vec<usize>,
    filter_input: Entity<InputState>,
    filter_query: String,
    show_all_connections: bool,
    auto_refresh: bool,
    is_loading: bool,
    last_error: Option<String>,
    last_updated: Option<Instant>,
    _filter_sub: Subscription,
    _refresh_task: Option<Task<()>>,
    _auto_refresh_task: Task<()>,
}

impl PortGuardView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filtrar por porta, processo, PID ou tag...")
        });

        let filter_sub = cx.subscribe(&filter_input, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.filter_query = input.read(cx).value().to_string();
                this.filtered_indices = filter_ports(&this.raw_ports, &this.filter_query);
                cx.notify();
            }
        });

        let auto_refresh_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(AUTO_REFRESH_INTERVAL).await;
                let ok = this.update(cx, |view, cx| {
                    if view.auto_refresh && !view.is_loading {
                        view.trigger_refresh(cx);
                    }
                });
                if ok.is_err() {
                    break;
                }
            }
        });

        let mut view = Self {
            raw_ports: Vec::new(),
            filtered_indices: Vec::new(),
            filter_input,
            filter_query: String::new(),
            show_all_connections: false,
            auto_refresh: true,
            is_loading: false,
            last_error: None,
            last_updated: None,
            _filter_sub: filter_sub,
            _refresh_task: None,
            _auto_refresh_task: auto_refresh_task,
        };
        view.trigger_refresh(cx);
        view
    }

    pub fn trigger_refresh(&mut self, cx: &mut Context<Self>) {
        if self.is_loading {
            return;
        }
        self.is_loading = true;
        cx.notify();

        let show_all = self.show_all_connections;
        let scan_task = cx.background_executor().spawn(async move {
            let scanner = DefaultPortScanner::default();
            let mut controller = DefaultProcessController::default();

            let result = if show_all {
                scanner.scan_all()
            } else {
                scanner.scan_listening()
            };

            result.map(|mut ports| {
                controller.enrich_ports(&mut ports);
                ports
            })
        });

        self._refresh_task = Some(cx.spawn(async move |this, cx| {
            let result = scan_task.await;
            let _ = this.update(cx, |view, cx| {
                view.is_loading = false;
                match result {
                    Ok(ports) => {
                        view.raw_ports = ports;
                        view.filtered_indices = filter_ports(&view.raw_ports, &view.filter_query);
                        view.last_error = None;
                        view.last_updated = Some(Instant::now());
                    }
                    Err(err) => {
                        view.last_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn toggle_show_all(&mut self, cx: &mut Context<Self>) {
        self.show_all_connections = !self.show_all_connections;
        self.is_loading = false;
        self.trigger_refresh(cx);
    }

    fn toggle_auto_refresh(&mut self, cx: &mut Context<Self>) {
        self.auto_refresh = !self.auto_refresh;
        cx.notify();
    }

    fn confirm_kill(
        &mut self,
        pid: u32,
        port: u16,
        proc_name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let weak_view = cx.weak_entity();
        let desc = format!(
            "Deseja encerrar o processo '{proc_name}' (PID {pid}) vinculado a porta {port}?"
        );

        window.open_alert_dialog(cx, move |alert, _, _| {
            let weak_view = weak_view.clone();
            let proc_name = proc_name.clone();
            let desc = desc.clone();

            alert
                .confirm()
                .centered()
                .title("Encerrar processo")
                .description(desc)
                .ok_text("Encerrar processo")
                .ok_variant(ButtonVariant::Danger)
                .cancel_text("Cancelar")
                .on_ok(move |_, window, cx| {
                    let weak_view = weak_view.clone();
                    let proc_name = proc_name.clone();
                    let kill_future = cx.background_executor().spawn(async move {
                        let controller = DefaultProcessController::default();
                        controller.kill_process(pid)
                    });

                    window
                        .spawn(cx, async move |cx| {
                            let result = kill_future.await;
                            let _ = cx.update(|window, cx| match result {
                                Ok(()) => {
                                    window.push_notification(
                                        Notification::success(format!(
                                            "Processo '{proc_name}' (PID {pid}) encerrado."
                                        )),
                                        cx,
                                    );
                                    let _ = weak_view.update(cx, |view, cx| {
                                        view.is_loading = false;
                                        view.trigger_refresh(cx);
                                    });
                                }
                                Err(err) => {
                                    window.push_notification(
                                        Notification::error(format!(
                                            "Falha ao encerrar PID {pid}: {err}"
                                        )),
                                        cx,
                                    );
                                }
                            });
                        })
                        .detach();

                    true
                })
        });
    }

    fn status_subtitle(&self) -> String {
        if self.is_loading {
            return "Atualizando portas e processos em segundo plano...".to_string();
        }
        if let Some(err) = &self.last_error {
            return format!("Erro na leitura: {err}");
        }
        match self.last_updated {
            Some(at) => {
                let secs = at.elapsed().as_secs();
                if secs == 0 {
                    "Atualizado agora mesmo".to_string()
                } else {
                    format!("Atualizado ha {secs}s")
                }
            }
            None => "Aguardando primeira leitura...".to_string(),
        }
    }
}

impl Render for PortGuardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = compute_metrics(&self.raw_ports, &self.filtered_indices);
        let subtitle = self.status_subtitle();
        let show_all = self.show_all_connections;
        let auto_refresh = self.auto_refresh;
        let is_loading = self.is_loading;

        let success_color = cx.theme().success;
        let primary_color = cx.theme().primary;
        let warning_color = cx.theme().warning;
        let border_color = cx.theme().border;
        let secondary_bg = cx.theme().secondary;
        let muted_fg = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let danger_color = cx.theme().danger;

        let header = page_header(
            "PortGuard",
            subtitle,
            Some(
                Button::new("pg-refresh")
                    .small()
                    .primary()
                    .icon(IconName::RefreshCw)
                    .label(if is_loading {
                        "Atualizando..."
                    } else {
                        "Atualizar"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.trigger_refresh(cx);
                    }))
                    .into_any_element(),
            ),
            cx,
        );

        let stats = h_flex()
            .w_full()
            .gap_3()
            .child(stat_card(
                "Portas visiveis",
                metrics.visible_count.to_string(),
                primary_color,
                cx,
            ))
            .child(stat_card(
                "Em escuta",
                metrics.listening_count.to_string(),
                success_color,
                cx,
            ))
            .child(stat_card(
                "RAM total",
                format_bytes(metrics.total_ram_bytes),
                warning_color,
                cx,
            ));

        let controls = h_flex()
            .w_full()
            .items_center()
            .gap_2()
            .child(
                div().flex_1().min_w(px(220.)).child(
                    Input::new(&self.filter_input)
                        .small()
                        .cleanable(true)
                        .prefix(IconName::Search),
                ),
            )
            .child(
                Button::new("pg-toggle-mode")
                    .small()
                    .when(show_all, |b| b.warning())
                    .when(!show_all, |b| b.secondary())
                    .label(if show_all {
                        "Todas as conexoes"
                    } else {
                        "Somente escutando"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_show_all(cx);
                    })),
            )
            .child(
                Button::new("pg-toggle-auto")
                    .small()
                    .when(auto_refresh, |b| b.success())
                    .when(!auto_refresh, |b| b.ghost())
                    .label(if auto_refresh {
                        "Auto 3s: ON"
                    } else {
                        "Auto 3s: OFF"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_auto_refresh(cx);
                    })),
            );

        let table_header = table_header_bar(
            vec![
                div().w(px(72.)).child("PORTA").into_any_element(),
                div().w(px(54.)).child("PROTO").into_any_element(),
                div().w(px(110.)).child("ESTADO").into_any_element(),
                div().w(px(72.)).child("PID").into_any_element(),
                div()
                    .flex_1()
                    .min_w(px(140.))
                    .child("PROCESSO")
                    .into_any_element(),
                div().w(px(90.)).child("RAM").into_any_element(),
                div().w(px(110.)).child("TAG").into_any_element(),
                div().w(px(90.)).child("ACAO").into_any_element(),
            ],
            cx,
        );

        let rows: Vec<_> = self
            .filtered_indices
            .iter()
            .enumerate()
            .filter_map(|(row_ix, &port_ix)| {
                let entry = self.raw_ports.get(port_ix)?;
                let port = entry.port;
                let proto = entry.protocol.to_string();
                let is_listening = entry.state == PortState::Listening;
                let state_text = entry.state.to_string();
                let pid = entry.pid;
                let proc_name = entry
                    .process
                    .as_ref()
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| "desconhecido".to_string());
                let ram_text = entry
                    .process
                    .as_ref()
                    .map(|p| p.formatted_memory())
                    .unwrap_or_else(|| "-".to_string());
                let dev_tag = entry.dev_tag;
                let kill_name = proc_name.clone();

                let row_bg = if row_ix % 2 == 1 {
                    secondary_bg.opacity(0.45)
                } else {
                    gpui_kit::transparent_black()
                };

                Some(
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
                            div()
                                .w(px(72.))
                                .text_sm()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(port.to_string()),
                        )
                        .child(div().w(px(54.)).text_xs().text_color(muted_fg).child(proto))
                        .child(div().w(px(110.)).child(if is_listening {
                            Tag::success().small().child(state_text)
                        } else {
                            Tag::secondary().small().outline().child(state_text)
                        }))
                        .child(
                            div()
                                .w(px(72.))
                                .text_xs()
                                .text_color(muted_fg)
                                .child(pid.to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(140.))
                                .truncate()
                                .text_sm()
                                .text_color(fg)
                                .child(proc_name),
                        )
                        .child(div().w(px(90.)).text_xs().text_color(fg).child(ram_text))
                        .child(
                            div().w(px(110.)).child(match dev_tag {
                                Some(tag) => Tag::info().small().child(tag).into_any_element(),
                                None => div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child("-")
                                    .into_any_element(),
                            }),
                        )
                        .child(
                            div().w(px(90.)).child(
                                Button::new(("pg-kill", row_ix))
                                    .xsmall()
                                    .danger()
                                    .label("Encerrar")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.confirm_kill(pid, port, kill_name.clone(), window, cx);
                                    })),
                            ),
                        ),
                )
            })
            .collect();

        let body = if rows.is_empty() {
            if let Some(err) = &self.last_error {
                empty_state("Falha ao listar portas", err.clone(), cx).into_any_element()
            } else if is_loading {
                empty_state(
                    "Carregando portas...",
                    "Aguarde a coleta inicial do sistema operacional.",
                    cx,
                )
                .into_any_element()
            } else {
                empty_state(
                    "Nenhuma porta encontrada",
                    "Ajuste o filtro ou alterne entre conexoes em escuta e todas.",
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
            .gap_4()
            .child(header)
            .child(stats)
            .child(controls)
            .when_some(self.last_error.clone(), |this, err| {
                this.child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .border_1()
                        .border_color(danger_color)
                        .text_xs()
                        .text_color(danger_color)
                        .child(err),
                )
            })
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
