//! Blocos visuais reutilizáveis estilizados com a paleta semântica do RustHub.

use crate::theme::{BadgeColors, palette};
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, FontWeight, Hsla, ParentElement as _, SharedString, Styled as _, div, px,
};

/// Pílula compacta com contraste garantido nos modos claro e escuro.
pub fn pill_badge(label: impl Into<SharedString>, colors: BadgeColors) -> gpui_kit::Div {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .px(px(8.))
        .py(px(2.))
        .rounded_full()
        .bg(colors.bg)
        .border_1()
        .border_color(colors.border)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colors.fg)
        .child(label)
}

/// Cabeçalho padrão de página com título, subtítulo e área opcional de ações à direita.
pub fn page_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    right_slot: Option<AnyElement>,
    cx: &App,
) -> gpui_kit::Div {
    let p = palette(cx);
    let title: SharedString = title.into();
    let subtitle: SharedString = subtitle.into();

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .pb_3()
        .border_b_1()
        .border_color(p.border_subtle)
        .child(
            v_flex()
                .gap_1()
                .min_w_0()
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(div().text_sm().text_color(p.text_secondary).child(subtitle)),
        )
        .when_some(right_slot, |this, slot| this.child(slot))
}

/// Cartão de métrica com barra de acento superior, elevação e tipografia tabular.
pub fn stat_card(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    accent_color: Hsla,
    cx: &App,
) -> gpui_kit::Div {
    let p = palette(cx);
    let is_dark = cx.theme().is_dark();
    let mono_font = cx.theme().mono_font_family.clone();
    let label: SharedString = label.into();
    let value: SharedString = value.into();

    v_flex()
        .flex_1()
        .min_w(px(140.))
        .rounded_lg()
        .overflow_hidden()
        .bg(p.surface)
        .border_1()
        .border_color(p.border_subtle)
        .when(!is_dark, |card| card.shadow_xs())
        .child(div().h(px(2.)).w_full().bg(accent_color))
        .child(
            v_flex()
                .px_3()
                .py_3()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_muted)
                        .child(label),
                )
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .font_family(mono_font)
                        .text_color(accent_color)
                        .child(value),
                ),
        )
}

/// Estado vazio centralizado com ícone sutil e medida confortável de leitura.
pub fn empty_state(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    cx: &App,
) -> gpui_kit::Div {
    let p = palette(cx);
    let title: SharedString = title.into();
    let description: SharedString = description.into();

    v_flex()
        .size_full()
        .min_h(px(180.))
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .child(
            div()
                .w(px(40.))
                .h(px(40.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(p.surface_subtle)
                .border_1()
                .border_color(p.border_subtle)
                .child(Icon::new(IconName::Inbox).text_color(p.text_muted)),
        )
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .max_w(px(440.))
                .text_sm()
                .text_center()
                .text_color(p.text_secondary)
                .child(description),
        )
}

/// Barra superior padrão para cabeçalhos de tabelas e listas virtualizadas.
pub fn table_header_bar(children: Vec<AnyElement>, cx: &App) -> gpui_kit::Div {
    let p = palette(cx);

    h_flex()
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .bg(p.surface_subtle)
        .border_b_1()
        .border_color(p.border)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .children(children)
}
