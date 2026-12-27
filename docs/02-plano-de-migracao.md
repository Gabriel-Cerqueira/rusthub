# 02 - Plano de Migracao Incremental (7 Fases)

A estrategia abaixo evita reescrita total ("Big Bang"): ao final de **cada fase**, o workspace compila, os testes passam e voce consegue validar o progresso de forma segura.

> **Pre-requisito local:** na verificacao do ambiente, o `rustc`/`cargo` nao estava no `PATH` da sessao (apenas `git 2.56.0`). Antes de iniciar as fases de compilacao, garanta que o Rust toolchain (`rustup` com versao 1.85+ para `edition = "2024"`) esteja instalado e visivel no terminal.

---

## Visao Geral do Cronograma

```mermaid
flowchart TD
    F1["Fase 1: Repositorio + git subtree"]
    F2["Fase 2: Cargo Workspace raiz"]
    F3["Fase 3: Crates rusthub-core e rusthub-tui"]
    F4["Fase 4: Modularizacao do portguard"]
    F5["Fase 5: Modularizacao do devsweep"]
    F6["Fase 6: Hub unificado bins/rusthub"]
    F7["Fase 7: Testes, Fitness Functions e CI/CD"]

    F1 --> F2 --> F3 --> F4 --> F5 --> F6 --> F7
```

---

## Fase 1: Criacao do Repositorio e Fusao com Historico Git Intacto

**Objetivo:** juntar `portguard` e `devsweep` em um novo repositorio mantendo 100% dos commits originais de ambos os projetos (para `git log`, `git blame` e auditoria).

### Por que `git subtree`?
Ao contrario de copiar e colar arquivos (que apaga a historia), `git subtree add` importa a arvore de cada repositorio dentro de uma subpasta preservando todos os commits originais sem exigir submodulos externos ao clonar.

### Comandos (PowerShell)

```powershell
# 1. Crie a pasta do novo repositorio
mkdir C:\Users\Usuario\Documents\projetos\rusthub
cd C:\Users\Usuario\Documents\projetos\rusthub

# 2. Inicialize o Git com branch principal "main" e um commit inicial vazio/base
git init -b main
New-Item -ItemType File -Name ".gitignore" -Value "/target/`n" | Out-Null
git add .gitignore
git commit -m "chore: inicializa monorepo rusthub"

# 3. Adicione os dois repositorios originais preservando o historico
git subtree add --prefix=crates/portguard https://github.com/Gabriel-Cerqueira/portguard.git main
git subtree add --prefix=crates/devsweep https://github.com/Gabriel-Cerqueira/devsweep.git main
```

### Criterio de Pronto (Verificacao)
```powershell
git log --oneline -n 20
git log --oneline crates/portguard/ | Select-Object -First 5
git log --oneline crates/devsweep/ | Select-Object -First 5
```
Voce deve ver os commits antigos de `portguard` e `devsweep` preservados no mesmo repositorio.

---

## Fase 2: Estruturacao do Cargo Workspace Raiz

**Objetivo:** unificar metadados, edicao Rust, licenca, dependencias, lints e perfil de release em um unico ponto.

### Tarefas
1. Criar o `Cargo.toml` raiz seguindo o modelo de [01-arquitetura-modular.md](01-arquitetura-modular.md#4-cargotoml-raiz-de-referencia).
2. Adicionar o arquivo `LICENSE` (MIT) na raiz (corrigindo a ausencia atual no `portguard`).
3. Remover `crates/portguard/Cargo.lock` e `crates/devsweep/Cargo.lock` (o workspace usa um unico `Cargo.lock` na raiz).
4. Atualizar `crates/portguard/Cargo.toml` e `crates/devsweep/Cargo.toml` para herdar `version.workspace = true`, `edition.workspace = true`, `license.workspace = true` e dependencias `.workspace = true`.
5. Alinhar `devsweep` de `edition = "2021"` para `edition = "2024"` e ajustar eventuais avisos de compilacao.
6. Remover o bloco `[profile.release]` de `crates/devsweep/Cargo.toml` (agora centralizado na raiz).

> **Atencao ao lint `unsafe_code = "deny"`:** nesta fase, adicione temporariamente `#[allow(unsafe_code)]` em `crates/portguard/src/scanner.rs` e `crates/portguard/src/process.rs` para manter o build verde; na Fase 4 o `unsafe` sera isolado em `platform/windows.rs`.

### Criterio de Pronto (Verificacao)
```powershell
cargo check --workspace
cargo test --workspace
```
Ambos os comandos devem terminar sem erro, com um unico `Cargo.lock` e um unico diretorio `target/` na raiz.

---

## Fase 3: Construcao das Crates de Fundacao (`rusthub-core` e `rusthub-tui`)

**Objetivo:** extrair apenas o codigo realmente comum aos dois projetos para eliminar duplicacoes desde a base.

### Tarefas
1. Criar `crates/rusthub-core` (`cargo new crates/rusthub-core --lib`):
   - `src/format.rs`: implementar `format_bytes(bytes: u64) -> String` (cobrindo B, KB, MB, GB, TB) e `format_age(date: Option<DateTime<Local>>) -> String` com testes unitarios completos.
   - `src/descriptor.rs`: criar `ToolDescriptor` e `OutputFormat`.
   - `src/prompt.rs`: criar helper reutilizavel `confirm_prompt(message: &str) -> io::Result<bool>` aceitando `y`, `yes`, `s`, `sim`.
2. Criar `crates/rusthub-tui` (`cargo new crates/rusthub-tui --lib`):
   - `src/terminal.rs`: implementar `TerminalSession` com `Drop` (RAII) e `std::panic::set_hook`.
   - `src/theme.rs`: definir `Theme` com paleta coerente (cores de destaque, bordas arredondadas, aviso, erro, texto secundario).
   - `src/layout.rs`: mover `centered_rect`.
   - `src/status.rs`: criar `StatusToast` (substitui `Option<(String, Instant)>` no `portguard` e `Option<(String, DateTime<Local>)>` no `devsweep`).
   - `src/tool.rs`: definir a trait `TuiTool` e o enum `ToolAction`.
   - `src/widgets/`: extrair `header`, `search_bar`, `footer`, `confirm_modal` e `help_modal`.
3. Registrar ambas as crates em `[workspace.dependencies]` e `members` no `Cargo.toml` raiz.

### Criterio de Pronto (Verificacao)
```powershell
cargo test -p rusthub-core -p rusthub-tui
cargo clippy -p rusthub-core -p rusthub-tui -- -D warnings
```
Testes de `format_bytes`, `format_age`, `StatusToast` e `centered_rect` passando com zero warnings.

---

## Fase 4: Modularizacao do `portguard`

**Objetivo:** transformar o `portguard` em biblioteca limpa, tipada, sem `unsafe` espalhado e compativel com o Hub TUI.

### Tarefas
1. Criar `crates/portguard/src/lib.rs` exportando os modulos publicos (`domain`, `platform`, `cli`, `tui`, `error`).
2. Criar `src/error.rs` com `PortGuardError` usando `thiserror` (substituindo `Result<T, String>` em `scanner`, `process` e `cli`, e `Box<dyn Error>` em `main.rs`).
3. Reorganizar `model.rs` em `domain/model.rs` e `domain/tags.rs`, passando a usar `rusthub_core::format::format_bytes` (removendo `formatted_memory` duplicado e o calculo inline de RAM em `ui.rs`).
4. Criar `platform/traits.rs` (`PortScanner` e `ProcessController`) e mover todo codigo `windows-sys` para `platform/windows.rs`, mantendo `#[allow(unsafe_code)]` exclusivamente nesse arquivo e adicionando comentarios `// SAFETY:` em cada bloco `unsafe`.
5. Ajustar `cli.rs`:
   - Expor `PortGuardCli` (reutilizavel pelo `bins/rusthub`) preservando `list`, `inspect`, `kill` e porta direta (`<PORT>`).
   - Trocar confirmacao manual em `kill_port_process` por `rusthub_core::prompt::confirm_prompt`.
6. Modernizar `tui/app.rs`:
   - Substituir o clone de `filtered_ports: Vec<PortEntry>` por `filtered_indices: Vec<usize>` (projecao por indices, igual ao `devsweep`).
   - Substituir `status_message` por `StatusToast`.
   - Opcional (muito recomendado): mover a coleta de portas + `sysinfo` do auto-refresh (3s) para thread de background com `mpsc::channel` para evitar microtravamentos no teclado.
7. Atualizar `tui/views.rs` para usar `rusthub_tui::layout::centered_rect` e widgets compartilhados.
8. Implementar `impl TuiTool for PortGuardApp` em `tui/mod.rs`.
9. Manter `src/main.rs` minimo (usando `TerminalSession::enter()` e feature flag `standalone`).
10. Adicionar testes unitarios com *fakes* de `PortScanner` e `ProcessController` (sem depender da rede real da maquina).

### Criterio de Pronto (Verificacao)
```powershell
cargo test -p portguard
cargo check -p portguard --no-default-features --features cli
cargo build -p portguard --features standalone
```
A crate compila como biblioteca, como CLI pura (sem `ratatui`) e como binario standalone.

---

## Fase 5: Modularizacao do `devsweep`

**Objetivo:** integrar o `devsweep` ao core compartilhado, tipar erros de seguranca do cleaner e finalizar a pendencia da flag `--json`.

### Tarefas
1. Criar `src/error.rs` com `DevSweepError` e `SafetyViolation` usando `thiserror` em `validate_artifact_safety` (`cleaner/mod.rs`).
2. Substituir `devsweep::scanner::model::format_bytes` e `format_age` por re-exports de `rusthub_core::format` (mantendo compatibilidade com testes existentes).
3. Substituir `centered_rect` e configuracao manual de `enable_raw_mode` / `LeaveAlternateScreen` pelo uso de `rusthub-tui` (`TerminalSession`, `Theme`, `StatusToast`, widgets compartilhados).
4. Em `src/cli/args.rs` e `src/cli/runner.rs`:
   - Derivar `serde::Serialize` em `ProjectInfo` e `ArtifactFolder` (ou em DTOs de saida CLI).
   - Implementar efetivamente a flag `--json` ja declarada em `ScanArgs` usando `serde_json::to_string_pretty`.
   - Reutilizar `rusthub_core::prompt::confirm_prompt` no comando `clean`.
5. Revisar o modal `FilterEcosystem` em `src/ui/views.rs` e `events.rs` para refletir todos os 9 ecossistemas suportados em `rules.rs` (incluindo `Elixir` e `PhpComposer`, que ja existem em `rules.rs` e `CliEcosystem`, mas nao aparecem nas opcoes `0-7` atuais).
6. Implementar `impl TuiTool for DevSweepApp` preservando intactas as threads de varredura (`scan_path`) e limpeza (`clean_projects_threaded`) com `mpsc::channel` e `Arc<AtomicBool>`.
7. Adaptar `src/main.rs` para usar feature flag `standalone` e `TerminalSession`.

### Criterio de Pronto (Verificacao)
```powershell
cargo test -p devsweep
cargo run -p devsweep --features standalone -- scan . --json
cargo build -p devsweep --features standalone
```
Saida JSON valida no comando `scan --json` e todos os testes de seguranca do cleaner passando.

---

## Fase 6: Criacao do Hub Unificado (`bins/rusthub`)

**Objetivo:** entregar a experiencia unificada em um unico executavel `rusthub.exe`, tanto via CLI quanto via TUI interativa.

### Tarefas
1. Criar `bins/rusthub` (`cargo new bins/rusthub --bin`).
2. Criar `src/registry.rs`:
   - Funcao `registered_tools() -> Vec<ToolDescriptor>` para o comando `rusthub tools` e para o menu Launcher.
   - Funcao `build_tui_tools() -> Vec<Box<dyn TuiTool>>` instanciando `PortGuardApp` e `DevSweepApp`.
   > **Dica de performance:** considere *lazy initialization* (so disparar o scan de portas ou de disco quando o usuario selecionar a ferramenta pela primeira vez), evitando I/O desnecessario na abertura do Hub.
3. Criar `src/cli.rs` compondo `RootCommand::Ports(PortGuardCli)`, `RootCommand::Sweep(DevSweepCli)` e `RootCommand::Tools`.
4. Criar `src/hub.rs`:
   - Barra superior de abas mostrando as ferramentas registradas (ex.: `[1] PortGuard  [2] DevSweep`).
   - Loop unico de eventos (`tick_rate = 50ms`) usando `TerminalSession::enter()`.
   - Roteamento inteligente: se `active_tool.captures_input()` for `true`, encaminha todas as teclas para a ferramenta (exceto `Ctrl+C`); caso contrario, `F1`/`F2`... (ou `Ctrl+Tab` / `Alt+1..9`) trocam de ferramenta imediatamente.
   - Encerramento limpo (chama `drop` em `TerminalSession` mesmo em caso de erro).

### Criterio de Pronto (Verificacao)
```powershell
cargo run -p rusthub -- tools
cargo run -p rusthub -- ports list
cargo run -p rusthub -- sweep scan . --json
cargo run -p rusthub
```
Todos os fluxos funcionam a partir do unico binario `rusthub`, trocando entre `PortGuard` e `DevSweep` na TUI sem deixar o terminal corrompido ao sair.

---

## Fase 7: Testes, Governanca Arquitetural e CI/CD

**Objetivo:** proteger a modularidade ao longo do tempo (evitando que o codigo volte a acoplar) e automatizar builds de release.

### Tarefas
1. **Fitness Functions (governanca automatizada):**
   - No CI, validar com `cargo metadata` ou `cargo tree` que `portguard` nao depende de `devsweep` (e vice-versa) e que `rusthub-core` nao depende de `ratatui`.
   - Exemplo pratico em PowerShell para o CI:
     ```powershell
     $pgTree = cargo tree -p portguard -e normal
     if ($pgTree -match "devsweep") { throw "Violacao: portguard nao pode depender de devsweep" }
     $coreTree = cargo tree -p rusthub-core -e normal
     if ($coreTree -match "ratatui") { throw "Violacao: rusthub-core nao pode depender de ratatui" }
     ```
2. **Qualidade de codigo e documentacao:**
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `cargo doc --workspace --no-deps`
3. **Pipeline `.github/workflows/ci.yml`:**
   - Runner `windows-latest` para validar compilacao das APIs Win32 e `trash`.
   - Job adicional opcional em `ubuntu-latest` para validar que `rusthub-core` e `devsweep` continuam portaveis.
   - Job de release (disparado por tag `v*`) compilando `rusthub.exe` (e opcionalmente `portguard.exe` e `devsweep.exe`) e anexando no GitHub Releases.
4. **Atualizacao de documentacao:**
   - Copiar esta pasta `docs/` para o repositorio final e manter o `README.md` raiz atualizado com exemplos de uso e tabela de ferramentas.

### Criterio de Pronto (Verificacao)
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
cargo build --release -p rusthub
```
Zero warnings, documentacao gerada em `target/doc/`, binario final otimizado em `target/release/rusthub.exe`.
