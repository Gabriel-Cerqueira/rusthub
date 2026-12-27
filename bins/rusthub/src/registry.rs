//! Registro central de ferramentas plugadas no RustHub com lazy initialization.

use rusthub_core::ToolDescriptor;
use rusthub_tui::TuiTool;
use std::path::PathBuf;

/// Entrada de uma ferramenta registrada no Hub.
///
/// A instancia TUI so e criada quando o usuario abre a ferramenta pela primeira vez,
/// evitando scans de disco ou de rede desnecessarios na inicializacao do Hub.
pub struct ToolEntry {
    pub descriptor: ToolDescriptor,
    factory: Box<dyn FnMut() -> Box<dyn TuiTool>>,
    instance: Option<Box<dyn TuiTool>>,
}

impl ToolEntry {
    pub fn new<F>(descriptor: ToolDescriptor, factory: F) -> Self
    where
        F: FnMut() -> Box<dyn TuiTool> + 'static,
    {
        Self {
            descriptor,
            factory: Box::new(factory),
            instance: None,
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.instance.is_some()
    }

    pub fn ensure_loaded(&mut self) -> &mut dyn TuiTool {
        if self.instance.is_none() {
            self.instance = Some((self.factory)());
        }
        self.instance
            .as_deref_mut()
            .expect("instance initialized right above")
    }

    pub fn tick_if_loaded(&mut self) {
        if let Some(tool) = self.instance.as_deref_mut() {
            tool.tick();
        }
    }
}

/// Retorna apenas os descritores estaticos (usado em `rusthub tools`).
pub fn registered_descriptors() -> Vec<ToolDescriptor> {
    vec![portguard::DESCRIPTOR, devsweep::DESCRIPTOR]
}

/// Cria o registro completo de ferramentas disponiveis no Hub TUI.
pub fn build_registry(sweep_initial_path: Option<PathBuf>) -> Vec<ToolEntry> {
    let sweep_path = sweep_initial_path.unwrap_or_else(|| PathBuf::from("."));

    vec![
        ToolEntry::new(portguard::DESCRIPTOR, || {
            Box::new(portguard::tui::PortGuardApp::new())
        }),
        ToolEntry::new(devsweep::DESCRIPTOR, move || {
            Box::new(devsweep::tui::App::new(sweep_path.clone()))
        }),
    ]
}
