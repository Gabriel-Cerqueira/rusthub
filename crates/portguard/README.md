<div align="center">

<h1>PortGuard</h1>

<p>Veja quais processos estão usando portas TCP/UDP no Windows (PID, nome e RAM) e encerre direto do terminal, sem decorar <code>netstat -ano</code> + <code>taskkill</code>.</p>

<p>
  <img src="https://img.shields.io/badge/Rust-2024-181717?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/plataforma-Windows%2010%2F11-24292e?style=flat-square" alt="Windows 10/11">
  <a href="https://github.com/Gabriel-Cerqueira/rusthub/blob/main/LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT-181717?style=flat-square" alt="Licença MIT"></a>
</p>

<p>
  <a href="#uso-rapido">Uso rápido</a> ·
  <a href="#atalhos">Atalhos</a> ·
  <a href="#limitacoes">Limitações</a> ·
  <a href="#por-baixo-dos-panos">Por baixo dos panos</a>
</p>

</div>

> [!NOTE]
> O PortGuard agora também vive dentro do **[RustHub](https://github.com/Gabriel-Cerqueira/rusthub)** (como `rusthub ports` e na aba `F2`). Você ainda pode compilar e usar `portguard.exe` sozinho com `--features standalone`.

<!-- Substitua pelo GIF gravado no Windows Terminal (10s, < 3 MB) -->
<p align="center">
  <img src="assets/portguard-demo.gif" width="760" alt="Interface de terminal do PortGuard mostrando portas ativas e detalhes do processo">
  <br>
  <sub><em>[Adicionar GIF em <code>assets/portguard-demo.gif</code> filtrando uma porta com <code>/</code> e abrindo o modal de confirmação]</em></sub>
</p>

---

## Por que eu fiz isso

Muitas vezes fora do meu horário de serviço, eu deixava o backend rodando para adiantar coisas para o próximo dia. E como eu fazia isso, fora do meu horário de trabalho, eu fazia isso após fazer algo, como por exemplo jogar. Quando eu jogo, normalmente utilizo a Steam, e junto dela utilizo o millenium para adicionar plugins na Steam. O millenium utilizava a mesma porta para rodar do que a aplicação backendo do meu antigo trabalho. 

Isso fez eu pensar que talvez outros problemas de porta que eu tive talvez também envolvessem o millenium. Como eu tinha preguiça de ir mais a fundo no windows, seja no terminal ou no gerenciador, para encontrar o problema, decidi fazer uma solução.

Fiz o PortGuard para resolver isso em dois segundos, tanto pelo painel no terminal quanto direto por comando.

---

## Uso rápido

```powershell
# Abrir o painel interativo (TUI)
portguard

# Inspecionar uma porta específica direto
portguard 3000

# Listar portas em escuta (ou todas com --all, ou em JSON com --json)
portguard list
portguard list --all --json

# Encerrar o processo que está na porta (pede confirmação antes)
portguard kill 3000
```

Saída real do `portguard list`:

```text
PORT   PROTO  PID      PROCESS              RAM        TAG             STATE
--------------------------------------------------------------------------------
53     UDP    2836     svchost.exe          13.8 MB    -               LISTENING
135    TCP    1816     svchost.exe          18.2 MB    -               LISTENING
```

<details>
<summary><strong>Como compilar sozinho ou usar via Releases</strong></summary>

<br>

- **Sem Rust:** baixe `portguard.exe` na aba de [Releases](https://github.com/Gabriel-Cerqueira/portguard/releases) (repositório standalone anterior).
- **A partir do RustHub (código mais atual):**

```powershell
cargo build --release -p portguard --features standalone
# Gera: target\release\portguard.exe
```

Se quiser rodar de qualquer pasta no terminal, mova o `.exe` para uma pasta sua (ex.: `C:\Ferramentas`) e adicione ao `Path` do Windows.

</details>

---

## Atalhos

No painel interativo, `?` abre esta lista na própria tela:

<details>
<summary><strong>Ver todos os atalhos da TUI</strong></summary>

<br>

| Tecla | Ação |
| :--- | :--- |
| `Up` / `Down` ou `j` / `k` | Navegar pelas portas |
| `/` | Filtrar por porta, PID, nome do processo ou tag |
| `Tab` | Alternar entre apenas `LISTENING` e todas as conexões |
| `Shift + K` ou `x` | Pedir confirmação para encerrar o processo selecionado |
| `r` | Atualizar imediatamente |
| `?` / `h` | Abrir ajuda |
| `q` / `Esc` | Voltar ao Hub / sair |

</details>

---

## Limitações

- **Windows 10/11 apenas:** a leitura nativa de portas usa APIs Win32 (`GetExtendedTcpTable` e `GetExtendedUdpTable`). Linux e macOS não são suportados hoje.
- **Somente IPv4** no scanner nativo atual.
- **Processos de sistema:** encerrar processos protegidos ou de outros usuários exige terminal como Administrador (a ferramenta nunca pede elevação sozinha).

---

## Por baixo dos panos

- **`domain/`:** tipos de porta/processo e tags automáticas (`Node/JS`, `PostgreSQL`, `MySQL`, `Redis`, `Vite/Frontend`, etc.).
- **`platform/`:** traits `PortScanner` e `ProcessController`. As únicas chamadas `unsafe` do workspace ficam confinadas em `platform/windows.rs`, com comentários `// SAFETY:`.
- **`tui/` e `cli.rs`:** interface com `ratatui` (filtro por índices, sem clonar a lista inteira a cada tecla) e comandos `clap` com suporte a `--json`.

```powershell
cargo test -p portguard
```

---

<p align="center">
  <sub>Feito por <a href="https://github.com/Gabriel-Cerqueira">Gabriel Cerqueira</a> · Licença MIT</sub>
</p>
