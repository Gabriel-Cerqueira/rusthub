//! Contrato de carregamento sob demanda (lazy) para ferramentas GUI do RustHub.

use gpui_kit::{AnyView, App, Window};
use rusthub_core::ToolDescriptor;

type ViewFactory = Box<dyn FnMut(&mut Window, &mut App) -> AnyView>;

/// Tom semântico usado na borda de acento e no badge da ferramenta no Hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolTone {
    Brand,
    Info,
    Warning,
    Success,
}

/// Entrada de ferramenta registrada no Hub desktop.
///
/// A view GPUI só é criada quando o usuário abre a ferramenta pela primeira vez,
/// evitando varreduras de disco ou de rede na abertura inicial do RustHub.
pub struct GuiToolEntry {
    pub descriptor: ToolDescriptor,
    pub badge: &'static str,
    pub tone: ToolTone,
    factory: ViewFactory,
    instance: Option<AnyView>,
}

impl GuiToolEntry {
    pub fn new<F>(
        descriptor: ToolDescriptor,
        badge: &'static str,
        tone: ToolTone,
        factory: F,
    ) -> Self
    where
        F: FnMut(&mut Window, &mut App) -> AnyView + 'static,
    {
        Self {
            descriptor,
            badge,
            tone,
            factory: Box::new(factory),
            instance: None,
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.instance.is_some()
    }

    pub fn ensure_loaded(&mut self, window: &mut Window, cx: &mut App) -> AnyView {
        if let Some(view) = &self.instance {
            return view.clone();
        }
        let view = (self.factory)(window, cx);
        self.instance = Some(view.clone());
        view
    }
}
