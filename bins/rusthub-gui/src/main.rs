//! Ponto de entrada da interface gráfica desktop (GPUI) do RustHub.

mod hub;
mod registry;

use gpui_kit::{
    App, AppContext as _, KeyBinding, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions,
    px, size,
};
use hub::RustHubWindow;

gpui_kit::actions!(
    rusthub_gui,
    [
        Quit,
        OpenHub,
        OpenTool1,
        OpenTool2,
        OpenTool3,
        NextTool,
        ToggleTheme
    ]
);

fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-1", OpenHub, None),
        KeyBinding::new("ctrl-2", OpenTool1, None),
        KeyBinding::new("ctrl-3", OpenTool2, None),
        KeyBinding::new("ctrl-4", OpenTool3, None),
        KeyBinding::new("ctrl-tab", NextTool, None),
        KeyBinding::new("ctrl-shift-t", ToggleTheme, None),
    ]);
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            rusthub_gpui::theme::apply_default_theme(cx);
            bind_keys(cx);

            let bounds = gpui_kit::Bounds::centered(None, size(px(1240.), px(780.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.), px(600.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("RustHub".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| RustHubWindow::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
