//! Contrato Microkernel para ferramentas plugáveis no Hub TUI do RustHub.

use crossterm::event::KeyEvent;
use ratatui::{Frame, layout::Rect};
use rusthub_core::ToolDescriptor;

/// Ação devolvida por uma ferramenta ao Hub após processar um evento de teclado.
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

/// Contrato mínimo para qualquer ferramenta ser hospedada dentro do Hub TUI.
pub trait TuiTool {
    /// Retorna os metadados estáticos da ferramenta.
    fn descriptor(&self) -> ToolDescriptor;

    /// Chamado a cada tick do loop principal para drenar canais `mpsc` e animar progresso.
    fn tick(&mut self);

    /// Renderiza a interface da ferramenta dentro de `area` (ja descontada a barra do Hub).
    fn render(&mut self, frame: &mut Frame, area: Rect);

    /// Processa um evento de teclado quando esta ferramenta esta em foco.
    fn handle_key(&mut self, key: KeyEvent) -> ToolAction;

    /// Indica se a ferramenta está capturando texto ou exibindo modal bloqueante.
    /// Quando `true`, o Hub não intercepta atalhos de troca de aba.
    fn captures_input(&self) -> bool {
        false
    }

    /// Lista de atalhos da ferramenta para o modal de ajuda.
    fn keybindings(&self) -> &[(&'static str, &'static str)];
}
