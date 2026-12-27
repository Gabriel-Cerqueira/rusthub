# RustHub

**RustHub** e uma suite modular e extensivel de utilitarios em Rust para desenvolvedores, nascida da unificacao dos projetos [`portguard`](https://github.com/Gabriel-Cerqueira/portguard) e [`devsweep`](https://github.com/Gabriel-Cerqueira/devsweep) em um unico **Cargo Workspace** com arquitetura **Microkernel** (core estavel + ferramentas desacopladas).

---

## Ferramentas Incluidas

| ID CLI | Ferramenta | Descricao |
| :--- | :--- | :--- |
| `ports` | **PortGuard** | Visualiza portas TCP/UDP ativas, PID, consumo de memoria RAM, tags de servicos de dev e encerra processos com seguranca. |
| `sweep` | **DevSweep** | Detecta e limpa caches/artefatos descartaveis de 9 ecossistemas (`target/`, `node_modules/`, `.venv/`, `build/`, etc.), enviando para a Lixeira por padrao. |

Novas ferramentas podem ser adicionadas em `crates/<nova-tool>` seguindo o guia em [docs/03-como-adicionar-novos-projetos.md](docs/03-como-adicionar-novos-projetos.md), sem alterar o codigo das ferramentas existentes.

---

## Arquitetura do Workspace

```mermaid
flowchart TD
    Hub["bins/rusthub (CLI unificada + Hub TUI)"]
    Core["crates/rusthub-core (tipos, formatadores, prompt CLI)"]
    Tui["crates/rusthub-tui (TerminalSession RAII, Theme, TuiTool)"]
    Pg["crates/portguard (scanner, process, cli, tui)"]
    Ds["crates/devsweep (scanner, cleaner, cli, tui)"]

    Hub --> Core
    Hub --> Tui
    Hub --> Pg
    Hub --> Ds

    Pg --> Core
    Pg --> Tui
    Ds --> Core
    Ds --> Tui
    Tui --> Core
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
