# RustHub

**RustHub** e uma suite modular e extensivel de utilitarios em Rust para desenvolvedores, nascida da unificacao dos projetos [`portguard`](https://github.com/Gabriel-Cerqueira/portguard) e [`devsweep`](https://github.com/Gabriel-Cerqueira/devsweep) em um unico **Cargo Workspace** com arquitetura **Microkernel** (core estavel + ferramentas desacopladas).

---

## Ferramentas Incluidas

| ID CLI | Ferramenta | Descricao |
| :--- | :--- | :--- |
| `ports` | **PortGuard** | Visualiza portas TCP/UDP ativas, PID, consumo de memoria RAM, tags de servicos de dev e encerra processos com seguranca. |
| `sweep` | **DevSweep** | Detecta e limpa caches/artefatos descartaveis de 9 ecossistemas (`target/`, `node_modules/`, `.venv/`, `build/`, etc.), enviando para a Lixeira por padrao. |
| `temp` | **TempGuard** | Visualiza e limpa arquivos temporarios do sistema, navegadores e caches globais no Windows com validacao de seguranca. |

Novas ferramentas podem ser adicionadas em `crates/<nova-tool>` seguindo o guia em [docs/03-como-adicionar-novos-projetos.md](docs/03-como-adicionar-novos-projetos.md), sem alterar o codigo das ferramentas existentes.

---

## Arquitetura do Workspace

```mermaid
flowchart TD
    Hub["bins/rusthub (CLI unificada + Hub TUI)"]
    Gui["bins/rusthub-gui (Hub Desktop GPUI)"]
    Core["crates/rusthub-core (tipos, formatadores, prompt CLI)"]
    Fs["crates/rusthub-fs (guard, delete, reparse, stats)"]
    Tui["crates/rusthub-tui (TerminalSession RAII, Theme, TuiTool)"]
    Gpui["crates/rusthub-gpui (tema, componentes, GuiToolEntry)"]
    Pg["crates/portguard (scanner, process, cli, tui, gui)"]
    Ds["crates/devsweep (scanner, cleaner, cli, tui, gui)"]
    Tg["crates/tempguard (domain, locations, scanner, cleaner, gui)"]

    Hub --> Core
    Hub --> Tui
    Hub --> Pg
    Hub --> Ds

    Gui --> Core
    Gui --> Gpui
    Gui --> Pg
    Gui --> Ds
    Gui --> Tg

    Pg --> Core
    Pg --> Tui
    Pg --> Gpui
    Ds --> Core
    Ds --> Fs
    Ds --> Tui
    Ds --> Gpui
    Tg --> Core
    Tg --> Fs
    Tg --> Gpui
    Tui --> Core
    Gpui --> Core
```

- **Regra de isolamento:** ferramentas nunca dependem umas das outras.
- **`unsafe` confinado:** o workspace usa `unsafe_code = "deny"`; apenas `crates/portguard/src/platform/windows.rs` permite FFI Win32 com comentarios `// SAFETY:`.
- **Historico preservado:** `portguard` e `devsweep` foram importados via `git subtree add`, mantendo todos os commits originais no `git log`.

---

## Como Compilar e Usar

Requisitos: Rust stable 1.88+ (`edition = "2024"`, `resolver = "3"`).

### Binario Unificado (`rusthub`)

```powershell
# Executar o Hub TUI interativo (Launcher + abas F1..Fn)
cargo run -p rusthub

# Compilar release otimizado
cargo build --release -p rusthub
# Gera: target\release\rusthub.exe
```

### Comandos CLI Unificados

```powershell
# Listar ferramentas registradas
rusthub tools
rusthub tools --json

# PortGuard
rusthub ports
rusthub ports list
rusthub ports list --all --json
rusthub ports 3000
rusthub ports inspect 5432 --json
rusthub ports kill 3000 --force

# DevSweep
rusthub sweep C:\projetos
rusthub sweep scan C:\projetos --type node
rusthub sweep scan C:\projetos --json
rusthub sweep clean C:\projetos --dry-run
rusthub sweep clean C:\projetos --type rust --older-than 30 --yes
```

### Binarios Standalone (Opcionais)

```powershell
cargo build --release -p portguard --features standalone
cargo build --release -p devsweep --features standalone
```

### Interface Grafica Desktop (GPUI)

O binario `rusthub-gui` usa **GPUI + `gpui-component`** via `gpui-kit 1.2.0` com carregamento sob demanda (lazy) de **PortGuard**, **DevSweep** e **TempGuard**, preservando CLI e TUI funcionando em paralelo.

#### Pre-requisitos no Windows

- **Visual Studio 2022 Build Tools** com a carga **"Desktop development with C++"** (MSVC + Windows SDK).
- **CMake** disponivel no `PATH`.
- Toolchain Rust MSVC (`gnu` pode continuar como padrao para CLI/TUI):

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
```

#### Como Executar e Compilar

```powershell
# Executar em modo debug
cargo +stable-x86_64-pc-windows-msvc run -p rusthub-gui

# Compilar release otimizado
cargo +stable-x86_64-pc-windows-msvc build --release -p rusthub-gui
# Gera: target\release\rusthub-gui.exe
```

#### Atalhos da Interface Grafica

| Atalho | Acao |
| :--- | :--- |
| `Ctrl + 1` | Abrir o Launcher do Hub |
| `Ctrl + 2` .. `Ctrl + 4` | Alternar diretamente para PortGuard, DevSweep ou TempGuard |
| `Ctrl + Tab` | Ciclar para a proxima ferramenta |
| `Ctrl + Shift + T` | Alternar entre tema escuro e tema claro |
| `Ctrl + Q` | Encerrar o RustHub Desktop |

### Atalhos do Hub TUI

| Atalho | Acao |
| :--- | :--- |
| `F1` | Voltar ao Launcher do RustHub |
| `F2` .. `Fn` | Alternar diretamente para a aba da ferramenta |
| `Ctrl + Tab` | Ciclar para a proxima ferramenta |
| `Ctrl + Q` / `Ctrl + C` | Encerrar o RustHub com restauracao segura do terminal |

---

## Testes, Qualidade e Documentacao

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps --open
```

---

## Documentacao Completa

| Documento | Conteudo |
| :--- | :--- |
| [docs/01-arquitetura-modular.md](docs/01-arquitetura-modular.md) | Arvore de diretorios, `Cargo.toml` raiz, contratos Rust (`TuiTool`, `TerminalSession`, `PortScanner`, `ProcessController`) e distribuicao flexivel. |
| [docs/02-plano-de-migracao.md](docs/02-plano-de-migracao.md) | Roteiro incremental em 7 fases utilizado para unificar os dois repositorios preservando o historico Git. |
| [docs/03-como-adicionar-novos-projetos.md](docs/03-como-adicionar-novos-projetos.md) | Playbook em 5 passos com templates prontos para plugar novas ferramentas ao RustHub. |
| [docs/04-guia-conceitual-e-adrs.md](docs/04-guia-conceitual-e-adrs.md) | Guia conceitual (Workspace, Feature Flags, `Box<dyn TuiTool>`, `mpsc` + `Arc<AtomicBool>`) e 4 ADRs formais. |

---

## Licenca

MIT - veja [LICENSE](LICENSE).
