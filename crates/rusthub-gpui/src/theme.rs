//! Configuração e alternância de tema claro/escuro usando `gpui-component`.

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{App, Window};

/// Aplica o tema escuro padrão ao iniciar a aplicação desktop.
pub fn apply_default_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
}

/// Alterna entre os temas escuro e claro em tempo de execução.
pub fn toggle_theme(window: &mut Window, cx: &mut App) {
    let next = if cx.theme().is_dark() {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    Theme::change(next, Some(window), cx);
}

/// Rótulo curto para o botão de alternância de tema conforme o modo atual.
pub fn toggle_theme_label(cx: &App) -> &'static str {
    if cx.theme().is_dark() {
        "Tema claro"
    } else {
        "Tema escuro"
    }
}
