//! Contrato Microkernel para ferramentas plugaveis no Hub TUI do RustHub.

use crossterm::event::KeyEvent;
use ratatui::{Frame, layout::Rect};
use rusthub_core::ToolDescriptor;

/// Acao devolvida por uma ferramenta ao Hub apos processar um evento de teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAction {
    /// Continua na ferramenta ativa sem acao especial do Hub.
    None,
    /// A ferramenta consumiu a tecla em modo de entrada ou modal.
    Captured,
    /// Solicita retorno ao menu launcher do Hub.
    BackToHub,
    /// Solicita encerramento completo do RustHub.
    QuitApp,
}

/// Contrato minimo para qualquer ferramenta ser hospedada dentro do Hub TUI.
pub trait TuiTool {
    /// Retorna os metadados estaticos da ferramenta.
    fn descriptor(&self) -> ToolDescriptor;

    /// Chamado em cada tick do loop principal para drenar canais `mpsc` e animar progresso.
    fn tick(&mut self);

    /// Renderiza a interface da ferramenta dentro de `area` (ja descontada a barra do Hub).
    fn render(&mut self, frame: &mut Frame, area: Rect);

    /// Processa um evento de teclado quando esta ferramenta esta em foco.
    fn handle_key(&mut self, key: KeyEvent) -> ToolAction;

    /// Indica se a ferramenta esta capturando texto ou exibindo modal bloqueante.
    /// Quando `true`, o Hub nao intercepta atalhos de troca de aba.
    fn captures_input(&self) -> bool {
        false
    }

    /// Lista de atalhos da ferramenta para o modal de ajuda.
    fn keybindings(&self) -> &[(&'static str, &'static str)];
}
