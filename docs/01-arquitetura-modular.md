# 01 - Arquitetura Modular (`Cargo Workspace` + `Microkernel`)

Este documento especifica a arquitetura alvo para unificar `portguard`, `devsweep` e futuras ferramentas em Rust em um unico repositorio modular, testavel e extensivel.

---

## 1. Estilo Arquitetural Escolhido

A suite combina dois padroes complementares:

1. **Cargo Workspace (Monorepo nativo do Rust):**
   - Varias *crates* relacionadas coexistem no mesmo repositorio Git, compartilham um unico `Cargo.lock`, um unico diretorio `target/` e versoes centralizadas de dependencias.
2. **Microkernel (Core + Plug-ins):**
   - **Core (`rusthub-core` + `rusthub-tui`):** concentra apenas contratos estaveis, utilitarios neutros, tema visual, gestao segura do terminal e widgets compartilhados.
   - **Plug-ins (`portguard`, `devsweep`, futuras crates):** implementam dominios independentes seguindo os contratos do core.
   - **Orquestrador (`bins/rusthub`):** atua como *host* que registra as ferramentas, compoe a arvore de comandos CLI e executa o Hub TUI.

### Invariante Fundamental (Regra de Ouro)

> **Ferramentas nunca dependem umas das outras.**
> `portguard` nao pode importar `devsweep`, e `devsweep` nao pode importar `portguard`. Toda integracao ou compartilhamento passa pelo core (`rusthub-core` ou `rusthub-tui`).

---

## 2. Arvore de Diretorios Completa

```text
rusthub/
├── Cargo.toml                        # Manifesto do workspace raiz (dependencias, lints, release)
├── Cargo.lock                        # Lockfile UNICO para todas as crates
├── LICENSE                           # Licenca MIT compartilhada
├── README.md                         # Apresentacao, instalacao e uso rapido
├── .github/
│   └── workflows/
│       └── ci.yml                    # Test, clippy, fmt, doc e build de release (.exe)
├── docs/
│   ├── 01-arquitetura-modular.md
│   ├── 02-plano-de-migracao.md
│   ├── 03-como-adicionar-novos-projetos.md
│   └── 04-guia-conceitual-e-adrs.md
├── crates/
│   ├── rusthub-core/                  # Fundacao agnostica de UI (ZERO dependencia de ratatui/crossterm)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                # Re-exports publicos
│   │       ├── descriptor.rs         # ToolDescriptor, OutputFormat
│   │       ├── format.rs             # format_bytes, format_age (fonte unica de verdade)
│   │       └── prompt.rs             # confirm_prompt ("[y/N]") para comandos CLI
│   ├── rusthub-tui/                   # Camada compartilhada de terminal e widgets Ratatui
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── terminal.rs           # TerminalSession (RAII Drop + panic hook)
│   │       ├── theme.rs              # Theme (paleta, estilos e bordas unificadas)
│   │       ├── tool.rs               # Trait TuiTool e enum ToolAction
│   │       ├── layout.rs             # centered_rect e helpers de areas
│   │       ├── status.rs             # StatusToast (mensagens temporarias expiraveis)
│   │       └── widgets/
│   │           ├── mod.rs
│   │           ├── header.rs         # Cabecalho padrao de metricas
│   │           ├── search_bar.rs     # Barra de filtro ao vivo ("/")
│   │           ├── footer.rs         # Rodape de atalhos + status
│   │           ├── confirm_modal.rs  # Modal reutilizavel de confirmacao
│   │           └── help_modal.rs     # Modal reutilizavel de ajuda ("?" / "h")
│   ├── portguard/                    # Ferramenta 1: portas e processos de dev
│   │   ├── Cargo.toml                # Feature flags: default = ["cli", "tui"], opcional [[bin]]
│   │   └── src/
│   │       ├── lib.rs                # API publica da crate (novo!)
│   │       ├── main.rs               # Binario standalone opcional ([[bin]] name = "portguard")
│   │       ├── error.rs              # PortGuardError com thiserror
│   │       ├── domain/
│   │       │   ├── mod.rs
│   │       │   ├── model.rs          # Protocol, PortState, ProcessInfo, PortEntry
│   │       │   └── tags.rs           # infer_dev_tag
│   │       ├── platform/
│   │       │   ├── mod.rs
│   │       │   ├── traits.rs         # PortScanner e ProcessController
│   │       │   └── windows.rs        # Win32 IP Helper / TerminateProcess (#[allow(unsafe_code)])
│   │       ├── cli.rs                # PortGuardCli (subcomandos clap) e runners
│   │       └── tui/
│   │           ├── mod.rs            # impl TuiTool for PortGuardApp
│   │           ├── app.rs            # Estado com filtered_indices: Vec<usize> e auto-refresh async
│   │           └── views.rs          # Renderizacao usando widgets de rusthub-tui
│   └── devsweep/                     # Ferramenta 2: limpeza segura de caches de build
│       ├── Cargo.toml                # Feature flags: default = ["cli", "tui"], opcional [[bin]]
│       ├── tests/
│       │   └── integration_tests.rs
│       └── src/
│           ├── lib.rs
│           ├── main.rs               # Binario standalone opcional ([[bin]] name = "devsweep")
│           ├── error.rs              # DevSweepError / SafetyError com thiserror
│           ├── scanner/
│           │   ├── mod.rs
│           │   ├── model.rs          # Ecosystem, ArtifactFolder, ProjectInfo, ScanMessage
│           │   ├── rules.rs          # DetectionRule e RULES
│           │   ├── size.rs           # calculate_folder_stats
│           │   └── walker.rs         # scan_path (jwalk + mpsc + AtomicBool)
│           ├── cleaner/
│           │   └── mod.rs            # validate_artifact_safety, clean_artifact, threaded
│           ├── cli/
│           │   ├── mod.rs
│           │   ├── args.rs           # DevSweepCli (scan com --json real, clean, tui)
│           │   └── runner.rs         # Runners CLI com suporte a tabela e JSON
│           └── tui/
│               ├── mod.rs            # impl TuiTool for DevSweepApp
│               ├── app.rs            # Estado e processamento nao bloqueante dos canais mpsc
│               ├── events.rs         # Despacho de teclas
│               └── views.rs          # Renderizacao usando widgets de rusthub-tui
└── bins/
    └── rusthub/                       # Binario principal unificado
        ├── Cargo.toml
        └── src/
            ├── main.rs               # Entrypoint: parse clap -> CLI ou Hub TUI
            ├── cli.rs                # Roteador clap raiz (ports, sweep, tui, tools)
            ├── registry.rs           # Registro central de ferramentas (ToolDescriptor + factory)
            └── hub.rs                # Shell TUI com abas/launcher e roteamento de teclas
```

---

## 3. Grafo Estrito de Dependencias

A direcao das setas representa "depende de". Nenhum ciclo e permitido:

```mermaid
flowchart LR
    Bin["bins/rusthub"] --> Pg["crates/portguard"]
    Bin --> Ds["crates/devsweep"]
    Bin --> Tui["crates/rusthub-tui"]
    Bin --> Core["crates/rusthub-core"]

    Pg --> Tui
    Pg --> Core
    Ds --> Tui
    Ds --> Core
    Tui --> Core

    Pg -.-> Win["windows-sys / sysinfo"]
    Ds -.-> Fs["jwalk / rayon / trash / chrono"]
```

Regras de isolamento:
- **`rusthub-core`** depende apenas de bibliotecas leves e neutras (ex.: `chrono`, `thiserror`, `serde`). Nao importa `ratatui`, `crossterm` ou `windows-sys`.
- **`rusthub-tui`** depende de `rusthub-core`, `ratatui` e `crossterm`. Nao conhece regras de portas nem de limpeza de disco.
- **`portguard`** e **`devsweep`** dependem de `rusthub-core` e `rusthub-tui` (atras das feature flags `cli` e `tui`). Nunca dependem um do outro.
- **`bins/rusthub`** e o unico lugar que conhece a lista completa de ferramentas instaladas na suite.

---

## 4. `Cargo.toml` Raiz de Referencia

Centralizar metadados, versoes de dependencias, lints e perfil de release evita divergencias como a atual (`portguard` em edition `2024` vs `devsweep` em edition `2021`).

```toml
[workspace]
resolver = "3"
members = [
    "crates/rusthub-core",
    "crates/rusthub-tui",
    "crates/portguard",
    "crates/devsweep",
    "bins/rusthub",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
authors = ["Gabriel Cerqueira"]
license = "MIT"
repository = "https://github.com/Gabriel-Cerqueira/rusthub"

[workspace.dependencies]
# Crates internas
rusthub-core = { path = "crates/rusthub-core" }
rusthub-tui = { path = "crates/rusthub-tui" }
portguard = { path = "crates/portguard" }
devsweep = { path = "crates/devsweep" }

# UI e CLI compartilhadas
ratatui = "0.29"
crossterm = "0.28"
clap = { version = "4.5", features = ["derive"] }

# Erros e serializacao
thiserror = "2.0"
anyhow = "1.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Utilitarios usados por ferramentas especificas
chrono = { version = "0.4", features = ["serde"] }
sysinfo = "0.33"
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_NetworkManagement_IpHelper",
    "Win32_Networking_WinSock",
    "Win32_System_Threading",
] }
rayon = "1.10"
jwalk = "0.8"
trash = "5.2"

# Testes
tempfile = "3.17"

[workspace.lints.rust]
unsafe_code = "deny"

[workspace.lints.clippy]
unwrap_used = "warn"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

> **Dica de compatibilidade:** se a sua versao local do Cargo for anterior a `resolver = "3"` (introduzido no Rust 1.85 / edition 2024), confirme com `rustc --version` antes de compilar. Caso precise manter compatibilidade temporaria, `resolver = "2"` funciona com `edition = "2021"`.

Cada crate filha herda os valores do workspace assim:

```toml
[package]
name = "portguard"
version.workspace = true
edition.workspace = true
license.workspace = true

[lints]
workspace = true
```

---

## 5. Contratos Principais em Rust

Os contratos abaixo tornam a arquitetura Microkernel concreta em codigo.

### 5.1. Metadados da Ferramenta (`rusthub-core/src/descriptor.rs`)

```rust
/// Metadados estaticos exibidos no Hub TUI, na CLI (`rusthub tools`) e na ajuda.
#[derive(Debug, Clone, Copy)]
pub struct ToolDescriptor {
    /// Identificador curto usado em subcomandos CLI (ex.: "ports", "sweep").
    pub id: &'static str,
    /// Nome amigavel exibido em abas e cabecalhos (ex.: "PortGuard", "DevSweep").
    pub display_name: &'static str,
    /// Descricao concisa de uma linha.
    pub summary: &'static str,
    /// Versao da ferramenta (pode usar `env!("CARGO_PKG_VERSION")`).
    pub version: &'static str,
}

/// Formato de saida padrao para comandos CLI nao interativos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
}
```

### 5.2. Contrato de Plug-in TUI (`rusthub-tui/src/tool.rs`)

```rust
use crossterm::event::KeyEvent;
use rusthub_core::ToolDescriptor;
use ratatui::{Frame, layout::Rect};

/// Acao devolvida por uma ferramenta ao Hub apos tratar uma tecla ou tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAction {
    /// Nada especial; permanece na ferramenta atual.
    None,
    /// A ferramenta esta com input de texto ou modal aberto:
    /// o Hub nao deve interceptar teclas como 'q' ou atalhos de troca de aba.
    Captured,
    /// Solicita retorno ao menu launcher do Hub.
    BackToHub,
    /// Solicita encerramento da aplicacao inteira.
    QuitApp,
}

/// Contrato minimo para qualquer ferramenta rodar dentro do Hub TUI.
pub trait TuiTool {
    /// Retorna metadados estaticos da ferramenta.
    fn descriptor(&self) -> ToolDescriptor;

    /// Chamado em cada tick do loop (ex.: a cada 50ms) para drenar canais `mpsc`
    /// e atualizar spinners/progresso sem bloquear a renderizacao.
    fn tick(&mut self);

    /// Desenha a interface da ferramenta dentro da area destinada pelo Hub
    /// (ja descontada a barra superior de abas).
    fn render(&mut self, frame: &mut Frame, area: Rect);

    /// Processa um evento de teclado quando esta ferramenta esta ativa.
    fn handle_key(&mut self, key: KeyEvent) -> ToolAction;

    /// Indica se a ferramenta esta capturando digitacao ou modal bloqueante.
    /// Permite que o Hub saiba quando nao roubar atalhos globais.
    fn captures_input(&self) -> bool {
        false
    }

    /// Lista de atalhos exibida pelo modal de ajuda compartilhado.
    fn keybindings(&self) -> &[(&'static str, &'static str)];
}
```

### 5.3. Ciclo de Vida Seguro do Terminal (`rusthub-tui/src/terminal.rs`)

Em ambos os projetos atuais, se ocorrer um `panic!` enquanto o terminal esta em *raw mode*, o console do usuario fica travado sem eco de teclado. A `TerminalSession` resolve isso de forma centralizada com **RAII (`Drop`)** + **panic hook**:

```rust
use anyhow::Result;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{Stdout, stdout};

pub struct TerminalSession {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalSession {
    pub fn enter() -> Result<Self> {
        // Instala um panic hook que restaura o terminal antes de imprimir o backtrace.
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = restore_terminal_raw();
            original_hook(info);
        }));

        enable_raw_mode()?;
        let mut out = stdout();
        execute!(out, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(out);
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }

    pub fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = restore_terminal_raw();
        let _ = self.terminal.show_cursor();
    }
}

fn restore_terminal_raw() -> std::io::Result<()> {
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;
    Ok(())
}
```

### 5.4. Composicao de Subcomandos `clap` (`bins/rusthub/src/cli.rs`)

Cada ferramenta expoe sua propria struct de argumentos `clap`, e o binario raiz apenas compoe todas como subcomandos:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "rusthub", version, about = "Suite modular de utilitarios Rust para dev")]
pub struct RustHubCli {
    #[command(subcommand)]
    pub command: Option<RootCommand>,
}

#[derive(Subcommand, Debug)]
pub enum RootCommand {
    /// Monitoramento e gerenciamento de portas e processos (portguard)
    Ports(portguard::cli::PortGuardCli),

    /// Varredura e limpeza segura de caches de build (devsweep)
    Sweep(devsweep::cli::DevSweepCli),

    /// Lista todas as ferramentas registradas e suas versoes
    Tools,
}
```

Exemplos de uso resultante no terminal:
- `rusthub`: abre o Hub TUI unificado (navegavel por abas/launcher).
- `rusthub ports`: abre diretamente a TUI do `portguard`.
- `rusthub ports list --all`: lista conexoes TCP/UDP.
- `rusthub ports 3000`: inspeciona a porta 3000.
- `rusthub ports kill 3000 --force`: encerra o processo da porta 3000.
- `rusthub sweep C:\projetos`: abre a TUI do `devsweep` na pasta informada.
- `rusthub sweep scan C:\projetos --type node --json`: saida estruturada em JSON.
- `rusthub sweep clean C:\projetos --dry-run`: simula limpeza sem apagar nada.

### 5.5. Abstracao de SO no `portguard` (`crates/portguard/src/platform/traits.rs`)

Isolar chamadas `unsafe` atras de traits traz dois ganhos imediatos: testabilidade (com *fakes* em memoria nos testes unitarios) e extensibilidade futura para Linux/macOS:

```rust
use crate::domain::model::PortEntry;
use crate::error::PortGuardError;

/// Contrato de descoberta de portas ativas no sistema operacional.
pub trait PortScanner {
    fn scan_all(&self) -> Result<Vec<PortEntry>, PortGuardError>;

    fn scan_listening(&self) -> Result<Vec<PortEntry>, PortGuardError> {
        Ok(self
            .scan_all()?
            .into_iter()
            .filter(|entry| entry.state == crate::domain::model::PortState::Listening)
            .collect())
    }
}

/// Contrato de controle de ciclo de vida de processos.
pub trait ProcessController {
    fn terminate(&self, pid: u32) -> Result<(), PortGuardError>;
}
```

Apenas `crates/portguard/src/platform/windows.rs` recebe `#[allow(unsafe_code)]` no topo do arquivo (com comentario `// SAFETY:` em cada bloco `unsafe`). Todo o resto do workspace permanece 100% safe Rust.

---

## 6. Distribuicao Flexivel: Binario Unico e Binarios Standalone

Com **Cargo Feature Flags**, o mesmo workspace gera dois formatos de distribuicao sem duplicar uma linha de codigo:

- **Binario unificado (padrao):**
  ```powershell
  cargo build --release -p rusthub
  # Gera: target\release\rusthub.exe
  ```
- **Binarios individuais (standalone):**
  Cada ferramenta pode declarar um alvo `[[bin]]` opcional condicionado a uma feature `standalone`:
  ```toml
  # Em crates/portguard/Cargo.toml
  [features]
  default = ["cli", "tui"]
  cli = ["dep:clap"]
  tui = ["dep:ratatui", "dep:crossterm", "dep:rusthub-tui"]
  standalone = ["cli", "tui"]

  [[bin]]
  name = "portguard"
  path = "src/main.rs"
  required-features = ["standalone"]
  ```
  Assim:
  ```powershell
  cargo build --release -p portguard --features standalone
  # Gera: target\release\portguard.exe

  cargo build --release -p devsweep --features standalone
  # Gera: target\release\devsweep.exe
  ```

Isso permite manter o fluxo de uso antigo (para quem ja se acostumou a digitar `portguard` ou `devsweep`) enquanto evolui o Hub unificado `rusthub`.
