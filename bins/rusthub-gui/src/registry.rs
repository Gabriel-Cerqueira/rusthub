//! Registro central de ferramentas plugadas no Hub GUI (carregamento sob demanda).

use gpui_kit::AppContext as _;
use rusthub_gpui::{GuiToolEntry, ToolTone};

/// Cria a lista de ferramentas exibidas na sidebar e no Launcher do RustHub Desktop.
pub fn build_gui_registry() -> Vec<GuiToolEntry> {
    vec![
        GuiToolEntry::new(
            portguard::DESCRIPTOR,
            "Rede",
            ToolTone::Info,
            |window, cx| {
                cx.new(|cx| portguard::gui::PortGuardView::new(window, cx))
                    .into()
            },
        ),
        GuiToolEntry::new(
            devsweep::DESCRIPTOR,
            "Disco",
            ToolTone::Warning,
            |window, cx| {
                cx.new(|cx| devsweep::gui::DevSweepView::new(None, window, cx))
                    .into()
            },
        ),
        GuiToolEntry::new(
            tempguard::DESCRIPTOR,
            "Sistema",
            ToolTone::Success,
            |window, cx| {
                cx.new(|cx| tempguard::gui::TempGuardView::new(window, cx))
                    .into()
            },
        ),
    ]
}
