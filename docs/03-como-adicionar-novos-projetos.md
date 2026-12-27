# 03 - Como Adicionar Novos Projetos (Playbook de Extensibilidade)

Um dos principais objetivos da unificacao e permitir que voce adicione uma 3a, 4a ou 5a ferramenta em Rust sem alterar `portguard`, `devsweep` ou o nucleo do sistema.

Neste guia, usamos como exemplo didatico uma ferramenta hipotetica chamada **`envguard`** (que inspeciona e valida arquivos `.env` de projetos locais). O mesmo procedimento vale para qualquer nova ferramenta (ex.: `dockersweep`, `gitsync`, `logwatch`, `benchkit`).

---

## Os 5 Passos para Plugar uma Nova Ferramenta

### Passo 1: Criar a crate e registra-la no Workspace

```powershell
cargo new crates/envguard --lib
```

No `Cargo.toml` raiz, adicione duas linhas:

```toml
[workspace]
members = [
    # ... crates existentes ...
    "crates/envguard",
]

[workspace.dependencies]
# ... dependencias existentes ...
envguard = { path = "crates/envguard" }
```

### Passo 2: Configurar `crates/envguard/Cargo.toml`

Use as dependencias e lints herdados do workspace, separando feature flags `cli` e `tui`:

```toml
[package]
name = "envguard"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Validador de arquivos .env e variaveis de ambiente locais"

[lints]
workspace = true

[features]
default = ["cli", "tui"]
cli = ["dep:clap"]
tui = ["dep:ratatui", "dep:crossterm", "dep:rusthub-tui"]
standalone = ["cli", "tui"]

[dependencies]
rusthub-core.workspace = true
thiserror.workspace = true
serde.workspace = true

# Opcionais por feature
clap = { workspace = true, optional = true }
ratatui = { workspace = true, optional = true }
crossterm = { workspace = true, optional = true }
rusthub-tui = { workspace = true, optional = true }

[dev-dependencies]
tempfile.workspace = true

[[bin]]
name = "envguard"
path = "src/main.rs"
required-features = ["standalone"]
```

### Passo 3: Implementar Dominio, Erro, CLI e `TuiTool`

Estrutura minima recomendada:

```text
crates/envguard/
├── src/
│   ├── lib.rs
│   ├── error.rs      # EnvGuardError com thiserror
│   ├── domain.rs     # Logica pura (facil de testar sem terminal)
│   ├── cli.rs        # #[cfg(feature = "cli")]
│   ├── tui.rs        # #[cfg(feature = "tui")] impl TuiTool
│   └── main.rs       # Opcional para uso standalone
└── tests/
    └── integration_tests.rs
```

**Template de `src/lib.rs`:**

```rust
pub mod domain;
pub mod error;

#[cfg(feature = "cli")]
pub mod cli;

#[cfg(feature = "tui")]
pub mod tui;

use rusthub_core::ToolDescriptor;

pub const DESCRIPTOR: ToolDescriptor = ToolDescriptor {
    id: "env",
    display_name: "EnvGuard",
    summary: "Inspeciona e valida arquivos .env e variaveis ausentes",
    version: env!("CARGO_PKG_VERSION"),
};
```

**Template de `src/cli.rs`:**

```rust
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct EnvGuardCli {
    #[command(subcommand)]
    pub command: Option<EnvCommand>,
}

#[derive(Subcommand, Debug)]
pub enum EnvCommand {
    /// Verifica diferencas entre .env e .env.example
    Check {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

pub fn run(cli: EnvGuardCli) -> anyhow::Result<()> {
    match cli.command {
        Some(EnvCommand::Check { path, json }) => {
            // Chama logica de dominio pura (sem println dentro do domain.rs)
            let _ = (path, json);
            Ok(())
        }
        None => Ok(()),
    }
}
```

**Template de `src/tui.rs`:**

```rust
use crossterm::event::{KeyCode, KeyEvent};
use rusthub_core::ToolDescriptor;
use rusthub_tui::tool::{ToolAction, TuiTool};
use ratatui::{Frame, layout::Rect, widgets::{Block, Borders, Paragraph}};

pub struct EnvGuardApp {
    pub is_searching: bool,
    pub show_help: bool,
}

impl EnvGuardApp {
    pub fn new() -> Self {
        Self {
            is_searching: false,
            show_help: false,
        }
    }
}

impl TuiTool for EnvGuardApp {
    fn descriptor(&self) -> ToolDescriptor {
        crate::DESCRIPTOR
    }

    fn tick(&mut self) {
        // Drena canais mpsc aqui (sem bloquear o frame!)
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::default().title(" EnvGuard ").borders(Borders::ALL);
        let p = Paragraph::new("Nenhum arquivo .env analisado ainda.").block(block);
        frame.render_widget(p, area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> ToolAction {
        match key.code {
            KeyCode::Char('?') | KeyCode::Char('h') => {
                self.show_help = !self.show_help;
                ToolAction::Captured
            }
            KeyCode::Esc if self.show_help => {
                self.show_help = false;
                ToolAction::Captured
            }
            KeyCode::Char('q') => ToolAction::BackToHub,
            _ => ToolAction::None,
        }
    }

    fn captures_input(&self) -> bool {
        self.is_searching || self.show_help
    }

    fn keybindings(&self) -> &[(&'static str, &'static str)] {
        &[
            ("r", "Reescanear diretorio"),
            ("/", "Filtrar chaves"),
            ("? / h", "Ajuda"),
            ("q", "Voltar ao Hub"),
        ]
    }
}
```

### Passo 4: Registrar em `bins/rusthub`

Adicione `envguard.workspace = true` em `bins/rusthub/Cargo.toml` e conecte em dois pontos pequenos:

1. Em `bins/rusthub/src/cli.rs`:
   ```rust
   #[derive(Subcommand, Debug)]
   pub enum RootCommand {
       Ports(portguard::cli::PortGuardCli),
       Sweep(devsweep::cli::DevSweepCli),
       Env(envguard::cli::EnvGuardCli),
       Tools,
   }
   ```
2. Em `bins/rusthub/src/registry.rs`:
   ```rust
   pub fn registered_tools() -> Vec<ToolDescriptor> {
       vec![
           portguard::DESCRIPTOR,
           devsweep::DESCRIPTOR,
           envguard::DESCRIPTOR,
       ]
   }

   pub fn build_tui_tools() -> Vec<Box<dyn TuiTool>> {
       vec![
           Box::new(portguard::tui::PortGuardApp::new()),
           Box::new(devsweep::tui::DevSweepApp::new(".")),
           Box::new(envguard::tui::EnvGuardApp::new()),
       ]
   }
   ```

> **Observacao sobre feature flags no `bins/rusthub`:** no futuro, voce pode ate tornar cada ferramenta opcional no `bins/rusthub` (ex.: `cargo build -p rusthub --no-default-features --features "ports,sweep"`) para gerar builds menores sob medida.

### Passo 5: Criar Testes e Validar Regras do Workspace

```powershell
cargo test -p envguard
cargo tree -p envguard -e normal
cargo clippy -p envguard --all-targets -- -D warnings
cargo test --workspace
```

---

## Convencoes de Atalhos (Evitando Colisoes no Hub TUI)

Como o `portguard` ja usa `Tab` (alternar `LISTENING` / `ALL`) e tanto `portguard` quanto `devsweep` usam `/` (busca), `j`/`k` (navegacao), `r` (refresh), `?`/`h` (ajuda) e `q` (sair), siga esta convencao para que nenhuma ferramenta brigue com o Hub:

### Teclas Reservadas pelo Hub Global
*(Processadas antes da ferramenta, exceto `Ctrl+C` que sempre sai de forma segura)*

| Atalho Global | Acao no Hub |
| :--- | :--- |
| `Ctrl + C` | Encerramento imediato e restauracao RAII do terminal |
| `Alt + 1` .. `Alt + 9` | Pular direto para a ferramenta N (ignorado se `captures_input() == true`? Opcional: recomendado respeitar modais bloqueantes como `CleaningProgress`) |
| `F1` .. `F9` | Pular direto para a ferramenta N |
| `Ctrl + Tab` | Avancar para a proxima ferramenta na barra superior |
| `Esc` (no launcher) | Sair da suite |

### Teclas Livres e Padronizadas Dentro de Cada Ferramenta

| Atalho Padrao | Significado Convencionado |
| :--- | :--- |
| `Up` / `Down` ou `j` / `k` | Navegar linhas da tabela/lista |
| `PgUp` / `PgDown` | Rolar pagina |
| `/` | Ativar filtro/busca em tempo real (`captures_input() == true`) |
| `Tab` | Alternar modo interno da ferramenta (ex.: `LISTENING`/`ALL` no `portguard`) |
| `r` | Atualizar ou reiniciar varredura |
| `?` / `h` | Abrir modal de ajuda compartilhado |
| `q` | Voltar ao Hub (ou sair se rodando standalone) |
| `Esc` | Limpar busca ativa / fechar modal / voltar |

---

## Checklist Antes de Commitar uma Nova Ferramenta

- [ ] A crate esta registrada em `members` e `[workspace.dependencies]` no `Cargo.toml` raiz.
- [ ] `Cargo.toml` herda `version.workspace`, `edition.workspace`, `license.workspace` e `[lints] workspace = true`.
- [ ] Nao ha dependencia cruzada com outras ferramentas (`portguard`, `devsweep`, etc.).
- [ ] Nenhum codigo `unsafe` fora de modulos `platform/` devidamente justificados com `// SAFETY:`.
- [ ] Erros de dominio usam `thiserror` (sem `Result<T, String>` e sem `unwrap()` em fluxos de I/O).
- [ ] Formatacao de bytes/idades e `centered_rect` reutilizam `rusthub-core` e `rusthub-tui`.
- [ ] Operacoes lentas de I/O rodam em thread separada com `mpsc::channel` (sem travar `tick()`).
- [ ] Comandos CLI de leitura oferecem opcao `--json` quando fizer sentido para automacao.
- [ ] Existem testes unitarios cobrindo a logica de dominio em `src/` ou `tests/`.
- [ ] `cargo doc -p <nova-crate> --no-deps` gera documentacao limpa sem links quebrados.
