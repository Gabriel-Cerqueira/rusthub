//! Shell principal do RustHub Desktop com sidebar, Launcher em grade uniforme e abas lazy.

use crate::registry::build_gui_registry;
use crate::{NextTool, OpenHub, OpenTool1, OpenTool2, OpenTool3, Quit, ToggleTheme};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Context, FocusHandle, Focusable, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, div, px,
};
use rusthub_gpui::components::{empty_state, page_header, pill_badge};
use rusthub_gpui::theme::{palette, toggle_theme, toggle_theme_label};
use rusthub_gpui::{GuiToolEntry, ToolTone};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Hub,
    Tool(usize),
}

pub struct RustHubWindow {
    focus_handle: FocusHandle,
    entries: Vec<GuiToolEntry>,
    active: ActiveTab,
}

impl RustHubWindow {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        Self {
            focus_handle,
            entries: build_gui_registry(),
            active: ActiveTab::Hub,
        }
    }

    fn open_hub(&mut self, cx: &mut Context<Self>) {
        self.active = ActiveTab::Hub;
        cx.notify();
    }

    fn open_tool(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.ensure_loaded(window, cx);
            self.active = ActiveTab::Tool(index);
            cx.notify();
        }
    }

    fn cycle_next_tool(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }
        let next = match self.active {
            ActiveTab::Hub => 0,
            ActiveTab::Tool(idx) => (idx + 1) % self.entries.len(),
        };
        self.open_tool(next, window, cx);
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette(cx);
        let is_dark = cx.theme().is_dark();
        let active_fg = cx.theme().primary_foreground;
        let is_hub = self.active == ActiveTab::Hub;

        let mut nav_items = Vec::with_capacity(self.entries.len());
        for (idx, entry) in self.entries.iter().enumerate() {
            let is_active = self.active == ActiveTab::Tool(idx);
            let is_loaded = entry.is_loaded();
            let display_name = entry.descriptor.display_name;
            let shortcut = format!("Ctrl+{}", idx + 2);

            let btn = Button::new(("sidebar-tool", idx))
                .w_full()
                .justify_between()
                .when(is_active, |b| b.primary())
                .when(!is_active, |b| b.ghost())
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(div().w(px(7.)).h(px(7.)).rounded_full().bg(if is_loaded {
                                    if is_active { active_fg } else { p.success_text }
                                } else if is_active {
                                    active_fg.opacity(0.5)
                                } else {
                                    p.border
                                }))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(if is_active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if is_active {
                                            active_fg
                                        } else {
                                            p.text_primary
                                        })
                                        .child(display_name),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(if is_active {
                                    active_fg.opacity(0.85)
                                } else {
                                    p.text_muted
                                })
                                .child(shortcut),
                        ),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_tool(idx, window, cx);
                }));

            nav_items.push(btn);
        }

        v_flex()
            .w(px(232.))
            .h_full()
            .flex_shrink_0()
            .p_3()
            .gap_3()
            .bg(p.sidebar_bg)
            .border_r_1()
            .border_color(p.border_subtle)
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_2()
                    .child(
                        div()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded_md()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(p.badge_brand.bg)
                            .border_1()
                            .border_color(p.badge_brand.border)
                            .child(
                                Icon::new(IconName::PanelLeft)
                                    .small()
                                    .text_color(p.badge_brand.fg),
                            ),
                    )
                    .child(
                        v_flex()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text_primary)
                                    .child("RustHub"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_muted)
                                    .child(format!("Desktop v{}", env!("CARGO_PKG_VERSION"))),
                            ),
                    ),
            )
            .child(div().h(px(1.)).w_full().bg(p.border_subtle))
            .child(
                v_flex()
                    .flex_1()
                    .gap_1()
                    .child(
                        Button::new("sidebar-hub")
                            .w_full()
                            .justify_between()
                            .when(is_hub, |b| b.primary())
                            .when(!is_hub, |b| b.ghost())
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_2()
                                            .child(Icon::new(IconName::Inspector).small())
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(if is_hub {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(if is_hub {
                                                        active_fg
                                                    } else {
                                                        p.text_primary
                                                    })
                                                    .child("Hub"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if is_hub {
                                                active_fg.opacity(0.85)
                                            } else {
                                                p.text_muted
                                            })
                                            .child("Ctrl+1"),
                                    ),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_hub(cx);
                            })),
                    )
                    .child(
                        div()
                            .px_2()
                            .pt_4()
                            .pb_1()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_muted)
                            .child("FERRAMENTAS"),
                    )
                    .children(nav_items),
            )
            .child(div().h(px(1.)).w_full().bg(p.border_subtle))
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        Button::new("toggle-theme")
                            .w_full()
                            .secondary()
                            .small()
                            .icon(if is_dark {
                                IconName::Eye
                            } else {
                                IconName::EyeOff
                            })
                            .label(toggle_theme_label(cx))
                            .on_click(cx.listener(|_, _, window, cx| {
                                toggle_theme(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .px_2()
                            .text_xs()
                            .text_color(p.text_muted)
                            .child("Ctrl+Tab troca | Ctrl+Q sai"),
                    ),
            )
    }

    fn render_launcher(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette(cx);
        let is_dark = cx.theme().is_dark();

        let cards: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let d = entry.descriptor;
                let badge = entry.badge;
                let is_loaded = entry.is_loaded();
                let shortcut = format!("Ctrl+{}", idx + 2);
                let (accent, badge_colors) = match entry.tone {
                    ToolTone::Brand => (p.brand, p.badge_brand),
                    ToolTone::Info => (p.info_text, p.badge_info),
                    ToolTone::Warning => (p.warning_text, p.badge_warning),
                    ToolTone::Success => (p.success_text, p.badge_success),
                };

                v_flex()
                    .w_full()
                    .h(px(236.))
                    .rounded_lg()
                    .overflow_hidden()
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.border_subtle)
                    .when(!is_dark, |card| card.shadow_xs())
                    .child(div().h(px(3.)).w_full().bg(accent))
                    .child(
                        v_flex()
                            .flex_1()
                            .p_5()
                            .gap_3()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(pill_badge(badge, badge_colors))
                                            .child(
                                                h_flex()
                                                    .gap_1()
                                                    .when(is_loaded, |row| {
                                                        row.child(pill_badge(
                                                            "ativa",
                                                            p.badge_success,
                                                        ))
                                                    })
                                                    .child(pill_badge(
                                                        format!("v{}", d.version),
                                                        p.badge_neutral,
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .pt_1()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text_primary)
                                            .child(d.display_name),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child(d.summary),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .pt_3()
                                    .border_t_1()
                                    .border_color(p.border_subtle)
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(p.text_muted)
                                            .child(shortcut),
                                    )
                                    .child(
                                        Button::new(("open-card-tool", idx))
                                            .primary()
                                            .small()
                                            .label(if is_loaded { "Ir para aba" } else { "Abrir" })
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.open_tool(idx, window, cx);
                                            })),
                                    ),
                            ),
                    )
            })
            .collect();

        v_flex()
            .size_full()
            .p_6()
            .gap_6()
            .overflow_y_scrollbar()
            .child(page_header(
                "Bem-vindo ao RustHub",
                "Suite modular de ferramentas Rust. As ferramentas carregam sob demanda ao abrir cada aba.",
                None,
                cx,
            ))
            .child(if cards.is_empty() {
                empty_state(
                    "Nenhuma ferramenta registrada",
                    "Adicione ferramentas em bins/rusthub-gui/src/registry.rs.",
                    cx,
                )
                .into_any_element()
            } else {
                div()
                    .w_full()
                    .grid()
                    .grid_cols(3)
                    .gap_4()
                    .children(cards)
                    .into_any_element()
            })
    }
}

impl Focusable for RustHubWindow {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RustHubWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.active {
            ActiveTab::Hub => self.render_launcher(cx).into_any_element(),
            ActiveTab::Tool(idx) => {
                if let Some(entry) = self.entries.get_mut(idx) {
                    entry.ensure_loaded(window, cx).into_any_element()
                } else {
                    self.render_launcher(cx).into_any_element()
                }
            }
        };
        let sidebar = self.render_sidebar(cx);
        let p = palette(cx);
        let font_family = cx.theme().font_family.clone();

        h_flex()
            .id("rusthub-root")
            .key_context("RustHub")
            .track_focus(&self.focus_handle)
            .font_family(font_family)
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &OpenHub, _, cx| this.open_hub(cx)))
            .on_action(cx.listener(|this, _: &OpenTool1, window, cx| {
                this.open_tool(0, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTool2, window, cx| {
                this.open_tool(1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTool3, window, cx| {
                this.open_tool(2, window, cx);
            }))
            .on_action(cx.listener(|this, _: &NextTool, window, cx| {
                this.cycle_next_tool(window, cx);
            }))
            .on_action(cx.listener(|_, _: &ToggleTheme, window, cx| {
                toggle_theme(window, cx);
            }))
            .size_full()
            .bg(p.canvas)
            .text_color(p.text_primary)
            .child(sidebar)
            .child(div().flex_1().h_full().min_w_0().min_h_0().child(content))
    }
}
