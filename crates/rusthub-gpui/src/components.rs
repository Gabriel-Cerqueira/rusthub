//! Blocos visuais reutilizáveis estilizados com o tema ativo do `gpui-component`.

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, App, Hsla, ParentElement as _, Styled as _, div, px};

/// Cabeçalho padrão de página com título, subtítulo e área opcional de ações à direita.
pub fn page_header(
    title: impl Into<gpui_kit::SharedString>,
    subtitle: impl Into<gpui_kit::SharedString>,
    right_slot: Option<AnyElement>,
    cx: &App,
) -> gpui_kit::Div {
    let theme = cx.theme();
    let title: gpui_kit::SharedString = title.into();
    let subtitle: gpui_kit::SharedString = subtitle.into();

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .pb_3()
        .border_b_1()
        .border_color(theme.border)
        .child(
            v_flex()
                .gap_1()
                .min_w_0()
                .child(
                    div()
                        .text_xl()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(theme.foreground)
                        .child(title),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(subtitle),
                ),
        )
        .when_some(right_slot, |this, slot| this.child(slot))
}

/// Cartão compacto de métrica com rótulo, valor em destaque e cor de acento.
pub fn stat_card(
    label: impl Into<gpui_kit::SharedString>,
    value: impl Into<gpui_kit::SharedString>,
    accent_color: Hsla,
    cx: &App,
) -> gpui_kit::Div {
    let theme = cx.theme();
    let label: gpui_kit::SharedString = label.into();
    let value: gpui_kit::SharedString = value.into();

    v_flex()
        .flex_1()
        .min_w(px(140.))
        .p_3()
        .gap_1()
        .rounded_lg()
        .bg(theme.secondary)
        .border_1()
        .border_color(theme.border)
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child(label),
        )
        .child(
            div()
                .text_lg()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(accent_color)
                .child(value),
        )
}

/// Estado vazio centralizado para tabelas e listagens sem resultados.
pub fn empty_state(
    title: impl Into<gpui_kit::SharedString>,
    description: impl Into<gpui_kit::SharedString>,
    cx: &App,
) -> gpui_kit::Div {
    let theme = cx.theme();
    let title: gpui_kit::SharedString = title.into();
    let description: gpui_kit::SharedString = description.into();

    v_flex()
        .size_full()
        .min_h(px(180.))
        .items_center()
        .justify_center()
        .gap_2()
        .p_6()
        .child(
            div()
                .text_base()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.foreground)
                .child(title),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(description),
        )
}

/// Barra superior padrão para cabeçalhos de tabelas/listas.
pub fn table_header_bar(children: Vec<AnyElement>, cx: &App) -> gpui_kit::Div {
    let theme = cx.theme();

    h_flex()
        .w_full()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .bg(theme.secondary)
        .border_b_1()
        .border_color(theme.border)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.muted_foreground)
        .children(children)
}
