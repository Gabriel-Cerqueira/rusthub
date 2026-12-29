# 04 - Guia Conceitual e ADRs (Decisoes de Arquitetura)

Este documento explica **como** os mecanismos do Rust usados neste projeto funcionam por baixo dos panos e registra o **por que** de cada decisao arquitetural (incluindo seus trade-offs e custos).

---

## Parte A: Conceitos Fundamentais de Rust na Pratica

### 1. Package vs Crate vs Module vs Workspace

Entender essa hierarquia evita confusao quando o projeto cresce:

- **Module (`mod`):** unidade logica dentro de uma crate que controla visibilidade e encapsulamento (`pub`, `pub(crate)`, privado por padrao). Ex.: `portguard::domain::tags`.
- **Crate:** unidade de compilacao do compilador `rustc`. Pode ser uma biblioteca (`src/lib.rs`) ou um binario (`src/main.rs`). Cada crate define uma fronteira forte de API e privacidade.
- **Package:** pasta com um `Cargo.toml`. Um package contem no maximo 1 crate de biblioteca (`lib.rs`) e quantas crates binarias quiser (`main.rs` ou `src/bin/*.rs`).
- **Workspace:** conjunto de packages gerenciados juntos no mesmo repositorio Git, compartilhando:
  - Um unico `Cargo.lock` (garante que todas as ferramentas usem exatamente a mesma versao de `ratatui`, `crossterm` e `clap`).
  - Um unico diretorio `target/` (compilar `devsweep` depois de `portguard` reaproveita dependencias ja compiladas).
  - Resolucao unificada de features.

### 2. Feature Flags (`cli`, `tui`, `standalone`)

Feature flags permitem compilacao condicional de partes da mesma crate:
- Se uma ferramenta de CI ou script futuro precisar apenas da biblioteca de varredura do `devsweep` sem compilar a interface de terminal, basta depender de `devsweep = { workspace = true, default-features = false }`.
- No `bins/rusthub`, as features `cli` e `tui` sao ativadas para montar a experiencia completa.
- A feature `standalone` habilita o `[[bin]]` individual (`portguard.exe` ou `devsweep.exe`), evitando baixar/vincular binarios extras quando nao sao pedidos.

> **Cuidado importante sobre features aditivas:** no Cargo, features devem ser sempre *aditivas* (ativar uma feature adiciona capacidade, nunca quebra ou remove comportamento de outra). Por isso `cli` e `tui` apenas acrescentam modulos e dependencias opcionais.

### 3. Polimorfismo no Hub TUI (`Box<dyn TuiTool>`)

Em Rust, existem duas formas de trabalhar com traits:

1. **Dispatch Estatico (`T: TuiTool` com Generics):** o compilador gera uma versao da funcao para cada tipo concreto (monomorfizacao). Excelente para codigo critico de CPU, mas um `Vec<T>` so aceita um unico tipo concreto por vez.
2. **Dispatch Dinamico (`Box<dyn TuiTool>` - Trait Object):** guarda um *fat pointer* (2 palavras de maquina: ponteiro para os dados da ferramenta na heap + ponteiro para a *vtable* com os metodos de `TuiTool`). Permite guardar ferramentas completamente diferentes no mesmo vetor:
   ```rust
   let tools: Vec<Box<dyn TuiTool>> = vec![
       Box::new(PortGuardApp::new()),
       Box::new(DevSweepApp::new(".")),
   ];
   ```

**Por que `Box<dyn TuiTool>` e ideal aqui?**
- O Hub TUI desenha frames a cada ~50ms (20 FPS) ou quando o usuario aperta uma tecla. O custo de 1 chamada indireta via *vtable* (nanossegundos) e irrelevante perto do tempo de desenho no terminal (milissegundos).
- A extensibilidade fica trivial: registrar uma nova ferramenta nao exige reescrever um `enum ToolVariant { Ports(...), Sweep(...), ... }` gigante com `match` em todo o Hub.

### 4. Concorrencia Responsiva na TUI (`mpsc` + `Arc<AtomicBool>`)

O `devsweep` ja implementa um padrao excelente que deve virar o padrao oficial da suite (inclusive para o auto-refresh de portas do `portguard`):

```mermaid
sequenceDiagram
    participant UI as "Loop TUI (thread principal, 50ms)"
    participant Worker as "Thread Worker (I/O pesado)"
    participant Flag as "Arc<AtomicBool> (cancel)"

    UI->>Worker: thread::spawn (move sender, cancel)
    loop A cada frame (50ms)
        UI->>UI: app.tick() usando rx.try_recv()
        UI->>UI: terminal.draw(render)
        Worker-->>UI: tx.send(MensagemDeProgresso)
    end
    UI->>Flag: store(true, Relaxed) ao cancelar ou reiniciar
    Worker->>Flag: load(Relaxed) e encerra graciosamente
```

Por que isso funciona tao bem?
- **Zero travamento de teclado:** a thread principal nunca espera `WalkDir`, `trash::delete` ou `sysinfo::refresh_processes`. Ela usa `try_recv()`, que retorna imediatamente se nao houver mensagem nova.
- **Zero `Mutex` pesado para dados da UI:** seguir a regra *"nao comunique compartilhando memoria; compartilhe memoria comunicando"* (`mpsc::channel`) evita deadlocks e facilita raciocinar sobre *ownership*.
- **Cancelamento cooperativo:** `Arc<AtomicBool>` permite abortar uma varredura antiga quando o usuario aperta `r` para iniciar outra, evitando resultados obsoletos sobrescrevendo a tela.

### 5. Por que `filtered_indices: Vec<usize>` em vez de clonar structs?

No `portguard` atual, `apply_filter` clona `self.raw_ports` inteiro (incluindo `String`, `Vec<String>` de `cmd_args` e `ProcessInfo`) toda vez que o usuario digita uma letra na barra de busca.

Ao seguir o padrao do `devsweep`:
- `raw_ports: Vec<PortEntry>` permanece como **unica fonte de verdade** (*single source of truth*).
- `filtered_indices: Vec<usize>` guarda apenas os numeros das posicoes (8 bytes cada em 64-bit) que passaram pelo filtro e ordenacao.
- Zero alocacoes de `String` ao digitar na busca e zero risco de dessincronizar estado entre lista original e lista filtrada.

---

## Parte B: Architecture Decision Records (ADRs)

Registros no formato de Michael Nygard documentando o contexto, a escolha feita e as consequencias (positivas **e** negativas).

---

### ADR-001: Adocao de Monorepo com Cargo Workspace

- **Status:** Aceito (proposto neste plano)
- **Contexto:** `portguard` e `devsweep` compartilham a mesma stack (`ratatui 0.29`, `crossterm 0.28`, `clap 4.5`), mas vivem em repositorios separados com edicoes diferentes (`2024` vs `2021`), licenca ausente em um deles e duplicacao de helpers basicos (`format_bytes`, `centered_rect`, setup do terminal). Adicionar futuras ferramentas em repositorios soltos multiplicaria esse custo de manutencao.
- **Decisao:** Unificar os projetos em um unico repositorio Git usando **Cargo Workspace**, preservando o historico de ambos via `git subtree add`.
- **Consequencias Positivas:**
  - Unico `Cargo.lock` e cache `target/` compartilhado entre todas as crates.
  - Versoes de dependencias, edicao Rust, licenca e perfil de release gerenciados em um unico lugar.
  - Refatoracoes que atravessam core e ferramentas ocorrem em um unico commit atomico.
- **Consequencias Negativas / Trade-offs:**
  - O repositorio cresce em tamanho e o tempo de `cargo test --workspace` aumenta conforme novas crates entram.
  - Pipelines de CI precisam ser cuidadosos com compilacao condicional de SO (ex.: `portguard` hoje depende de APIs Win32).
  - Quem desejar contribuir em apenas uma ferramenta ainda clona o repositorio inteiro (mitigado pelo baixo tamanho atual do codigo).

---

### ADR-002: Arquitetura Microkernel com Binario Unificado (`rusthub`) e Binarios Standalone Opcionais

- **Status:** Aceito (proposto neste plano)
- **Contexto:** Queremos uma experiencia unificada para o dia a dia (um unico binario com Hub TUI e subcomandos CLI), ao mesmo tempo mantendo facil extensibilidade para novos projetos e a possibilidade de distribuir ferramentas isoladas se necessario.
- **Decisao:** Adotar o estilo **Microkernel**: `rusthub-core` e `rusthub-tui` formam o nucleo estavel; cada ferramenta vive em sua propria crate sem depender das demais; `bins/rusthub` atua como *host* que compoe CLI e Hub TUI via `Box<dyn TuiTool>`. Cada ferramenta pode declarar um `[[bin]]` opcional atras da feature `standalone`.
- **Consequencias Positivas:**
  - Isolamento estrito de falhas e responsabilidades entre ferramentas.
  - Baixissimo acoplamento: adicionar uma nova ferramenta toca apenas `Cargo.toml` raiz e `bins/rusthub` (`cli.rs` e `registry.rs`).
  - Flexibilidade para distribuir `rusthub.exe` ou executaveis dedicados (`portguard.exe`, `devsweep.exe`).
- **Consequencias Negativas / Trade-offs:**
  - Maior quantidade de arquivos `Cargo.toml` e boilerplate inicial (feature flags, `ToolDescriptor`, `impl TuiTool`) para projetos muito pequenos.
  - O Hub precisa arbitrar atalhos globais vs atalhos locais (`captures_input()`), exigindo disciplina de UX nas novas ferramentas.
  - Um unico binario `rusthub.exe` carrega todas as dependencias das ferramentas habilitadas (tamanho ligeiramente maior que cada binario isolado, mitigado por `lto = true` e `strip = true`).

---

### ADR-003: Estrategia Hibrida de Tratamento de Erros (`thiserror` no Dominio, `anyhow` na Aplicacao)

- **Status:** Aceito (proposto neste plano)
- **Contexto:** Atualmente o `portguard` usa `Result<T, String>` (que perde estrutura e impede tratamento programatico pelo chamador) e `Box<dyn Error>`, enquanto o `devsweep` usa `anyhow::Result` ate mesmo na camada de biblioteca (`validate_artifact_safety`), dificultando distinguir tipos especificos de falha sem inspecionar strings.
- **Decisao:** Adotar `thiserror` para definir enums de erro tipados nas crates de biblioteca/dominio (`PortGuardError`, `DevSweepError`, `SafetyViolation`) e usar `anyhow::Result` apenas nas fronteiras de aplicacao (`cli` runners e `main.rs`).
- **Consequencias Positivas:**
  - Chamadores (CLI, TUI ou testes) podem fazer `match` exaustivo em erros de dominio (ex.: `SafetyViolation::OutsideProjectRoot` vs `IoError`).
  - Mensagens de erro claras e com contexto rico na CLI via `.context(...)` do `anyhow`.
  - Eliminacao de `Result<T, String>` e conversoes manuais `.map_err(|e| e.to_string())`.
- **Consequencias Negativas / Trade-offs:**
  - Duas crates de erro no workspace (`thiserror` e `anyhow`), embora ambas sejam leves e padrao de mercado em Rust.
  - Um pouco mais de codigo inicial ao declarar enums de erro em cada nova ferramenta.

---

### ADR-004: Encapsulamento de FFI `unsafe` (Win32) via Traits de Plataforma e Workspace Lints

- **Status:** Aceito (proposto neste plano)
- **Contexto:** O `portguard` realiza chamadas `unsafe` diretas a APIs Win32 (`GetExtendedTcpTable`, `GetExtendedUdpTable`, `OpenProcess`, `TerminateProcess`) dentro de `scanner.rs` e `process.rs`. Sem uma fronteira clara, fica facil o uso de `unsafe` se espalhar conforme a suite cresce e dificulta testar a logica sem executar chamadas reais ao kernel do Windows.
- **Decisao:** Ativar `unsafe_code = "deny"` em `[workspace.lints.rust]`. Criar as traits `PortScanner` e `ProcessController` em `crates/portguard/src/platform/traits.rs` e confinar todas as chamadas `windows-sys` em `crates/portguard/src/platform/windows.rs` com `#[allow(unsafe_code)]` local e comentarios `// SAFETY:` em cada bloco.
- **Consequencias Positivas:**
  - Superficie de auditoria de seguranca minima e claramente sinalizada.
  - Qualquer tentativa acidental de escrever `unsafe` em `rusthub-core`, `rusthub-tui`, `devsweep` ou futuras crates falha na compilacao.
  - Testes unitarios da CLI e da TUI do `portguard` podem usar *fakes* deterministas em memoria.
  - Caminho aberto para adicionar `platform/linux.rs` ou `platform/macos.rs` no futuro sem tocar no dominio nem na UI.
- **Consequencias Negativas / Trade-offs:**
  - Camada extra de indirecao (traits + structs adaptadoras) para um codigo que hoje roda apenas no Windows.
  - Requer manutencao de implementacoes *stub* ou compilacao condicional (`#[cfg(windows)]`) para que a suite compile em outros sistemas operacionais.

---

### ADR-005: Extracao da Crate `rusthub-fs` para Operacoes de Sistema de Arquivos

- **Status:** Aceito
- **Contexto:** Tanto o `devsweep` quanto o novo modulo `tempguard` precisam percorrer diretorios em paralelo para calcular tamanhos, detectar reparse points (symlinks, junctions, sockets) e executar exclusoes seguras com tratamento de arquivos em uso. Pela regra de ouro do workspace, ferramentas nao podem depender umas das outras.
- **Decisao:** Extrair `folder_stats`, `is_reparse_point`, `PathGuard` e `delete_entry` para uma crate de fundacao dedicada (`crates/rusthub-fs`), mantida 100% em Rust seguro (`unsafe_code = "deny"`).
- **Consequencias Positivas:**
  - Fonte unica de verdade para validacao de caminhos e protecao contra reparse points.
  - Zero duplicacao entre `devsweep` e `tempguard` (e futuras ferramentas de disco).
  - Isola `jwalk` e `trash` em um ponto reutilizavel e testavel de forma independente.
- **Consequencias Negativas / Trade-offs:**
  - Mais uma crate interna no workspace para manter e versionar em conjunto.

