# Development Stack — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Este documento é a **casa** da stack, das licenças de dependências e da toolchain. Nada aqui está instalado, compilado ou implementado: é plano. Decisões formais ficam em [`DECISIONS.md`](DECISIONS.md); APIs de sistema e PoCs ficam em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md); camadas e módulos ficam em [`ARCHITECTURE.md`](ARCHITECTURE.md).

> Precedência: ADR Aceito em [`DECISIONS.md`](DECISIONS.md) vence este arquivo. Item marcado "a avaliar" ou "candidata" **não** está aprovado e não entra no `Cargo.toml` sem ADR.

WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## 1. Princípios

| Princípio | Consequência |
|---|---|
| Aplicação nativa, um processo | Sem runtime web, sem serviço local, sem banco relacional (ADR-001, ADR-002, ADR-005) |
| Um framework de UI e um renderizador por vez | Segundo motor gráfico só com ADR |
| Sem crate "multiplataforma" genérica que esconda diferenças reais | A abstração de plataforma é nossa e mínima (ADR-004) |
| Dependência mínima e justificada | Ver seção 9 |
| Windows primeiro, Linux planejado | Linux: nada aprovado até a Fase 7 |
| Metas, não resultados | Nenhum número de desempenho aqui é medição |

## 2. Tecnologias aprovadas

"Aprovada" = decidida em ADR Aceito ou prevista pelo briefing de fundação. Versões são fixadas na Fase 1 (`Cargo.lock` versionado).

### 2.1 Camada compartilhada

| Tecnologia | Papel | ADR |
|---|---|---|
| Rust (edição 2024) | Linguagem única do produto | ADR-001 |
| Cargo | Dependências, build, testes, benches do crate | ADR-002 |
| `serde` + `serde_json` | Serialização do `config.json` versionado | ADR-005 |
| `tracing` | Logs estruturados locais; sem envio remoto | ADR-006 |

### 2.2 Adapter Windows (aprovadas)

| Tecnologia | Papel | ADR |
|---|---|---|
| `windows` (windows-rs) | Binding oficial das APIs Win32/COM/WinRT; único lugar com `unsafe` | ADR-004 |
| Win32 | Janelas, monitores, DPI, mensagens | ADR-004 |
| Windows Shell API | Lançamento, ícones, identidade de app, barra de apps | ADR-004 |
| DWM | Composição e backdrop (material de vidro depende de PoC-04) | ADR-004 (uso do backdrop: ADR-008, Proposta) |
| Windows Core Audio | Volume e eventos de áudio (a validar na PoC-09) | ADR-004 |

### 2.3 Adapter Linux (a avaliar na Fase 7 — nada aprovado)

| Tecnologia | Papel candidato | PoC |
|---|---|---|
| X11 (EWMH/ICCCM), crate candidata `x11rb` | Janela dock, lista e ativação de janelas | PoC-15 |
| Wayland (`wayland-client`) com `wlr-layer-shell`, `ext-foreign-toplevel-list`, `xdg-activation`; protocolos Plasma e `org_kde_kwin_blur` no KDE | Posição, camada, lista, ativação e blur | PoC-16, PoC-17 |
| D-Bus, crate candidata `zbus` | NetworkManager, UPower, StatusNotifierItem, badges | PoC-18 |
| Especificações Freedesktop (Desktop Entry, Icon Theme, XDG Base Directory, XDG Autostart) | Apps, ícones, caminhos, autostart | PoC-18 |
| PipeWire / PulseAudio | Volume e saída de áudio | PoC-18 |

Não presumir equivalência com o Windows. Ver ADR-013.

### 2.4 Ferramentas

| Ferramenta | Papel |
|---|---|
| `rustfmt` | Formatação (gate de CI) |
| `clippy` | Análise estática; meta: zero warnings (RNF-012) |
| `cargo test` | Testes unitários e de integração; `core`, `config` e `animation` sem FFI (RNF-013) |
| `cargo bench` / benches de funções puras | Layout e magnificação; metodologia em [`QUALITY.md`](QUALITY.md) |

### 2.5 CI/CD (planejada, não implementada)

| Tecnologia | Papel | ADR |
|---|---|---|
| GitHub Actions | Matriz Windows + Linux (`windows-latest`, `ubuntu-latest`; ARM64 depois, conforme runners): fmt, clippy, test, build release | ADR-014 (Proposta) |

Desde a Fase 1 a CI compila e testa as camadas compartilhadas também em Linux, para impedir vazamento de dependência do Windows (RNF-019).

### 2.6 Distribuição

| Tecnologia | Papel | ADR |
|---|---|---|
| GitHub Releases | Canal único de distribuição; rascunho revisado pelo mantenedor; `SHA256SUMS` | ADR-011, ADR-014 (Proposta) |
| Formatos Windows | Instalador EXE + ZIP portátil (x64; ARM64 futuro) | ADR-011 |
| Formatos Linux | AppImage + DEB + RPM (x64; ARM64 futuro) | ADR-011 |

Ferramenta do instalador EXE e assinatura de código: pendentes (ver seção 3 e seção 8).

## 3. Candidatas a avaliar

Nenhuma é adotada sem ADR. A tabela lista o critério de decisão e a PoC que decide.

Critérios comuns (briefing): **performance**, **transparência/composição visual**, **controle de HWND**, **hit-testing**, **DPI**, **manutenção**, **complexidade de integração**, **licença**.

| Candidata | O que decide | PoC / ADR |
|---|---|---|
| **Slint** (UI declarativa) | Janela sem borda, transparente, topmost, sem roubar foco, com acesso ao HWND; click-through; backdrop; custo de memória; licença e atribuição | PoC-01..04 · ADR-003 (Proposta) |
| winit direto | Só se o Slint limitar o controle da janela; custa reescrever a camada de UI | PoC-01 · novo ADR |
| Renderizador do Slint: FemtoVG (OpenGL, padrão) × Skia (no Windows pode usar Direct3D) × Skia software × software | Memória e CPU/GPU em repouso e animando a 60/120/144 Hz; qualidade de transparência | PoC-02 · ADR-010 (Pendente) |
| Direct2D, DirectComposition, DXGI, Direct3D | Só como plano B (seção 7) ou, no caso de DirectComposition, para backdrop | PoC-04 · ADR-008 |
| Windows UI Automation, AccessKit | Acessibilidade (RNF-011); AccessKit via Slint a validar | PoC-01 · novo ADR |
| Inno Setup, WiX (bundle Burn gera EXE), NSIS | Instalador EXE (MSIX fora do escopo inicial, ADR-011): sem admin quando possível, desinstalação limpa, licença, assinatura | ADR-011 (parte pendente) |
| `cargo-deny`, `cargo-audit` | Verificação de licença e vulnerabilidade de dependências na CI | ADR-014 |
| `tracing-appender` | Log rotativo local | ADR-006 |
| `thiserror` | Tipos de erro por módulo; avaliar na Fase 1 — critério: dependência pequena vs escrever `impl Error` à mão | Fase 1 |
| `cargo-deb`, `cargo-generate-rpm`, `linuxdeploy`/`appimagetool` | Empacotamento Linux | Fase 7 · ADR-011 |
| `x11rb`, `wayland-client`, `zbus` | Adapter Linux | PoC-15..18 · ADR-013 |

Notas sobre o Slint (verificadas em 16/dez/2026 na documentação pública do projeto):

- Backend padrão: **winit**. Os renderizadores são opções **do Slint**, não stacks separadas; a escolha é por feature Cargo ou `SLINT_BACKEND`. Os nomes das features variam entre versões: conferir na versão fixada.
- Acesso ao HWND: via `raw-window-handle` exposto pelo Slint/winit — validar na PoC-01.
- Regra: um framework de UI e um renderizador por vez.

## 4. Proibidas

| Tecnologia | Motivo |
|---|---|
| Electron | Runtime web embarcado: inviabiliza as metas de memória (RNF-001) e contradiz ADR-001 |
| Tauri com WebView2 | Idem: depende de WebView; produto deve ser genuinamente nativo |
| Chromium embarcado | Idem |
| React | Framework web; não se aplica a UI nativa em Rust |
| Next.js | Idem |
| Node.js como runtime desktop | Runtime extra e custo de memória sem benefício |
| Backend HTTP local | Superfície de ataque e custo sem necessidade; o produto é um processo local (ADR-002) |
| Banco de dados relacional | Persistência é JSON versionado (ADR-005) |
| Docker como dependência de execução | Produto desktop nativo; usuário não instala container |
| Microserviços | Monólito modular, um processo (ADR-002) |
| Infraestrutura em nuvem obrigatória | Local-first e offline-first (RNF-018) |

Também fora: ativos ou marcas da Apple, fonte San Francisco, APIs não documentadas como caminho principal (ver [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md)).

## 5. Licenças

### 5.1 Licença do projeto

O código do WinMcDock é **MIT** (arquivo [`LICENSE`](../LICENSE)). Dependências respeitam as próprias licenças; o projeto não relicencia código de terceiros.

### 5.2 Slint — licença tripla (ADR-003)

Fatos verificados em 16/dez/2026 na documentação pública do Slint. Reverificar na versão fixada na Fase 1.

| Licença | Efeito para o WinMcDock |
|---|---|
| GPLv3 | Obrigaria o binário distribuído a ser GPL — **conflita** com a intenção de distribuir o produto sob MIT |
| Slint Royalty-free 2.0 | Cobre aplicativos desktop sem custo. **Exige atribuição**: widget `AboutSlint` em tela ou diálogo "Sobre" acessível pelo menu de topo (ou splash), **ou** selo de atribuição do Slint em página pública de download. Uso embarcado (embedded) fica fora |
| Comercial | Alternativa paga; sem a exigência de atribuição do Royalty-free |

`[PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição]`

Default proposto (aguarda aval do mantenedor): Royalty-free 2.0 + `AboutSlint` na seção "Sobre" do painel de configurações + selo no README e na página de release. O código do WinMcDock continua MIT. No marco 0.1.0 não há painel de configurações (RF-015 é Fase 5); a atribuição proposta para essa versão é o selo Slint no README e na página da release — decisão dentro de [PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição].

### 5.3 Política de verificação de licença de dependência

| Regra | Detalhe |
|---|---|
| Antes de adicionar | Conferir a licença da crate e de suas dependências transitivas |
| Permissivas aceitas por padrão | MIT, Apache-2.0, BSD, ISC, Zlib, Unicode (lista final fixada no ADR da ferramenta) |
| Copyleft forte (GPL, AGPL) | Proibido em dependência linkada ao binário distribuído |
| Copyleft fraco (MPL, LGPL) | Só com ADR |
| Verificação automática | `cargo-deny` (licenças, avisos, fontes) e `cargo-audit` (vulnerabilidades) a avaliar para a CI — ADR-014 |
| Atribuição | Arquivo de avisos de terceiros gerado a partir das dependências e incluído nos artefatos de release `[PRECISA ESCLARECER: ferramenta e formato do arquivo de avisos de terceiros]` |

## 6. PoC descartada

Já houve uma prova de conceito com Rust e **Slint 1.19.1** no Windows: janela nativa sem borda, transparente e sobreposta a outros aplicativos; ícones provisórios, posição fixa, gradientes simples. Foi **descartada**, **não é código-base** do projeto oficial e **não existe benchmark validado** dela. Serve apenas como indício de viabilidade da abordagem; nenhum requisito é considerado provado por ela. As PoC-01..04 refazem as verificações com critério mensurável.

## 7. Plano B se o Slint falhar

Gatilho: PoC-01, PoC-03 ou PoC-04 mostrarem que o Slint não entrega controle de HWND, transparência, click-through ou backdrop compatíveis com RF-001, RF-006 e ADR-008, ou a licença for inaceitável (seção 5.2).

| Item | Plano |
|---|---|
| Janela | Janela Win32 própria (`windows-rs`), mesmo modelo de threads do ADR-012 |
| Desenho | Direct2D (2D) sobre DirectComposition (composição com transparência) |
| Camadas compartilhadas | `core`, `animation`, `config`, `icons` não mudam; muda `presentation` e `ui/` |
| Acessibilidade | UI Automation implementada manualmente (custo maior) |
| Linux | A UI do plano B é específica do Windows; Linux exigiria outra decisão |
| Formalização | **Exige ADR novo** que substitua o ADR-003; sem isso, não se migra |

## 8. Toolchain planejada (Fase 1+)

| Item | Plano |
|---|---|
| Edição Rust | 2024 |
| MSRV | A fixar na Fase 1 `[PRECISA ESCLARECER: qual versão mínima do Rust (MSRV) fixar na Fase 1?]` |
| `rust-toolchain.toml` | Planejado; fixa canal e componentes (`rustfmt`, `clippy`) |
| Alvos Windows | `x86_64-pc-windows-msvc` (primeiro); `aarch64-pc-windows-msvc` (futuro) |
| Alvos Linux | `x86_64-unknown-linux-gnu` (Fase 7); `aarch64-unknown-linux-gnu` (futuro) |
| Lockfile | `Cargo.lock` versionado; builds de release com `--locked` (RNF-020) |
| Pacote e binário | Pacote `winmcdock`, `[[bin]] name = "windock"` |
| Assinatura de código | `[PRECISA ESCLARECER: assinar binários? com qual certificado?]` |

Comandos de exemplo, **planejados para a Fase 1+** (não executar agora; não há `desktop/`):

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Na CI e no build de release, `cargo test` e `cargo build` rodam com `--locked` (RNF-020).

## 9. Política de dependências

| Regra | Detalhe |
|---|---|
| Justificar | Toda dependência nova vem com motivo, alternativa sem ela e custo (tamanho, memória, compilação) |
| Mínimo | Preferir biblioteca padrão e `windows` a crates intermediárias |
| Sem crate grande por pouca linha | Se o uso cabe em poucas linhas próprias, escreve-se o código |
| `Cargo.lock` versionado | Obrigatório, por ser aplicação |
| Features | Habilitar só as necessárias (`default-features = false` quando fizer sentido) |
| Dependência por alvo | Em `[target.'cfg(windows)'.dependencies]` e `[target.'cfg(target_os = "linux")'.dependencies]`; nada do Windows nas camadas compartilhadas |
| Registro | Dependência ou serviço novo = ADR em [`DECISIONS.md`](DECISIONS.md) |
| Segurança | Ver [`../SECURITY.md`](../SECURITY.md); verificação de avisos de vulnerabilidade na CI (a avaliar) |

## 10. Pendências

| Pendência | Marcador |
|---|---|
| Licença do Slint e atribuição | `[PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição]` |
| MSRV | `[PRECISA ESCLARECER: qual versão mínima do Rust (MSRV) fixar na Fase 1?]` |
| Ferramenta do instalador EXE | Pendente (ADR-011) |
| Assinatura de código | `[PRECISA ESCLARECER: assinar binários? com qual certificado?]` |
| Arquivo de avisos de terceiros | `[PRECISA ESCLARECER: ferramenta e formato do arquivo de avisos de terceiros]` |
