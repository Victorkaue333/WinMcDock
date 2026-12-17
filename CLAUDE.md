# CLAUDE.md — WinMcDock

Instruções para ferramentas de IA (Claude Code, Cursor, Codex, Copilot) que trabalham neste repositório. Leia primeiro em toda sessão.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Este arquivo é a instrução completa para agentes. O [`AGENTS.md`](AGENTS.md) resume e aponta para cá; **em divergência, este arquivo prevalece**. Decisões arquiteturais só mudam por ADR ([`doc/DECISIONS.md`](doc/DECISIONS.md)), com aval do mantenedor. Ponto sem decisão vira `[PRECISA ESCLARECER: <pergunta>]` — nunca uma escolha sua.

## 1. Identidade do projeto

| Campo | Valor |
|---|---|
| Nome | WinMcDock |
| O que é | Dock desktop nativa, flutuante, inspirada na Dock do macOS e adaptada às capacidades do Windows. Não é só um launcher: integra apps, janelas, indicadores e controles do sistema numa única barra |
| Plataformas | Windows 11 22H2+ (build 22621+) primeiro; Linux (X11 e Wayland) planejado para a Fase 7 |
| Linguagem | Rust (edição 2024; MSRV fixado na Fase 1) |
| Executável | `windock.exe` (Windows) · `windock` (Linux); pacote Cargo planejado `winmcdock` |
| Modelo | Local-first, offline-first. Sem conta, sem nuvem, sem telemetria por padrão |
| Versão inicial | `0.1.0` planejada (SemVer); nada publicado |
| Licença | MIT (`LICENSE`, não alterar) |
| Mantenedor | Victor Kauê |

Contexto de negócio: [`PROJECT_CONTEXT.md`](PROJECT_CONTEXT.md) e [`doc/BRIEFING.md`](doc/BRIEFING.md). WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## 2. Estado atual

- **Fase 0 — Product Foundation.** Só documentação. **Não existe código**, nem `desktop/`, nem Cargo, build, CI, release ou tag.
- Fases 1–7 (roadmap em [`doc/PRD.md`](doc/PRD.md)) **não estão autorizadas**. Cada fase começa só com autorização explícita do mantenedor.
- Nada neste repositório descreve funcionalidade implementada. Números de desempenho são **metas**, não resultados.
- Próxima etapa: Fase 1 — Desktop Foundation (inclui as PoCs bloqueantes). Não iniciar sem autorização.

## 3. Stack

Resumo; a casa é [`doc/STACK.md`](doc/STACK.md).

| Situação | Itens |
|---|---|
| Aprovadas (ADR) | Rust · Cargo · `serde` + `serde_json` · `tracing` · rustfmt · clippy · GitHub Actions (futura; ADR-014, Proposta) · GitHub Releases · Windows: `windows` (windows-rs), Win32, Shell API, DWM (ADR-004; uso do backdrop: ADR-008, Proposta), Core Audio |
| Proposta condicionada a PoC | **Slint** (UI declarativa) — ADR-003 pendente de PoC-01..04 e da escolha de licença. Renderizador: ADR-010 pendente (PoC-02) |
| Candidatas (avaliar com ADR) | winit direto, Direct2D, DirectComposition, UI Automation/AccessKit, `cargo-deny`/`cargo-audit`, `tracing-appender`; Linux: `x11rb`, `wayland-client`, `zbus`; empacotamento: Inno Setup, WiX, NSIS, `cargo-deb`, `cargo-generate-rpm`, `linuxdeploy` |
| Proibidas | Electron · Tauri com WebView2 · Chromium embarcado · React · Next.js · Node.js como runtime desktop · backend HTTP local · banco relacional · Docker como dependência de execução · microserviços · nuvem obrigatória |

Regra: um framework de UI e um renderizador por vez; segundo motor gráfico só com ADR. Sem crate "multiplataforma" genérica que esconda diferenças reais.

## 4. Restrições técnicas

Detalhe em [`doc/STACK.md`](doc/STACK.md) e [`SECURITY.md`](SECURITY.md).

- Aplicação nativa, um processo, sem runtime web e sem servidor local.
- Persistência em JSON versionado (ADR-005); sem banco.
- Sem API não documentada como caminho principal (ex.: `IPolicyConfig`, classes internas do Explorer); só como pesquisa, atrás de capacidade e fallback.
  Exceções aceitas pelo mantenedor: classes da barra nativa (ADR-020, camada B) e `IPolicyConfig` para trocar a saída de áudio (ADR-021).
- Sem privilégio de administrador, sem injeção de código, sem hooks globais invasivos, sem alteração permanente do sistema.
- Tudo funciona offline; nenhum dado sai da máquina.
- Sem polling de alta frequência; renderização só sob demanda (ADR-007).
- Sem ativos, ícones ou marcas da Apple. Fonte: Segoe UI Variable com fallback Segoe UI.

## 5. Arquitetura

Resumo; a casa é [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md). Detalhe de APIs e limites: [`doc/PLATFORM-INTEGRATION.md`](doc/PLATFORM-INTEGRATION.md).

- Monólito modular (ADR-002): um processo, um crate em `desktop/` (lib + bin `windock`), instância única.
- Camadas compartilhadas: `core` · `presentation` · `animation` · `config` · `icons` · `ui/` (design system) · `diagnostics`.
- Camada de abstração de plataforma `platform/` (ADR-004): traits por área + `Capabilities` (Suportado / Degradado / Indisponível). Adapters `platform/windows/` e `platform/linux/` (Fase 7).
- Regras de camada:
  - `core` não depende de nenhum outro módulo do projeto, nem de `windows`, nem de `slint`.
  - `animation` e `config` dependem só de `core`; `icons` depende de `core` (recebe bitmap bruto).
  - `presentation` depende de `core` + `animation` + Slint; `application` compõe tudo e escolhe o adapter.
  - `platform` depende de `core` e implementa as traits de `platform/mod.rs`.
- **`cfg(target_os)` só dentro de `platform/` e na composição em `application/`. `unsafe` e FFI só em `platform/windows/` (e `platform/linux/`).**
- Threads (ADR-012): UI (loop do Slint/winit) · plataforma (loop de mensagens próprio) · workers. A thread de UI nunca bloqueia em chamada de SO.
- Fluxo: evento da plataforma → `core` reduz o estado → `presentation` atualiza → Slint redesenha só se mudou. UI → `Command` → `core` valida → efeito na plataforma → evento de volta.
- Sem abstração especulativa: trait nasce quando a segunda implementação é planejada, com o mínimo de métodos.

## 6. Organização do repositório

Atual (Fase 0):

```text
README.md  AGENTS.md  CLAUDE.md  PROJECT_CONTEXT.md  SECURITY.md  LICENSE
doc/       índice em doc/README.md; templates em doc/templates/
assets/    referências visuais do mantenedor (conceito; leitura em doc/DESIGN.md §2.1) — não são ativos do app
```

Planejado (**não criar sem autorização da Fase 1**): `desktop/` (código Rust: `src/{application,core,presentation,animation,platform,config,icons,diagnostics}`, `ui/`, `assets/`, `tests/`, `benches/`), `doc/specs/` (specs de feature), `doc/milestones/` (docs de fase), `doc/benchmarks/` (relatórios). Estrutura completa em [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md).

Arquivo novo: ache a pasta pelo papel antes de criar. Sem arquivo solto na raiz de módulo.

## 7. Convenções de código Rust (a valer na Fase 1+)

- `rustfmt` obrigatório; `clippy` com `-D warnings`.
- Erros explícitos (`Result` com tipos de erro próprios); **sem `unwrap`/`expect` fora de teste** — exceção só com comentário do motivo.
- Todo bloco `unsafe` carrega `// SAFETY:` com a invariante que o sustenta; `unsafe` só em `platform/`.
- Nomes: `snake_case` (funções, módulos), `CamelCase` (tipos), `SCREAMING_SNAKE_CASE` (constantes); nome diz o domínio, não a tecnologia.
- Sem `catch` silencioso: erro é registrado em `tracing` ou propagado; nunca engolido.
- Comentário é curto e explica o **porquê** (regra não óbvia, workaround, invariante, unidade). Não narra investigação, histórico nem repete o código. Contexto de correção vai no commit ou no `doc/CHANGELOG.md`.
- Commits: Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`), com referência a RF/ADR quando houver. Só quando o mantenedor pedir.

## 8. Comandos

**Planejados, valem só a partir da Fase 1.** Nunca rode `cargo` ou qualquer um abaixo enquanto não existir `desktop/` e a fase não estiver autorizada.

| Quality gate (planejado) | Comando |
|---|---|
| Formatação | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` |
| Testes | `cargo test --all-targets` |
| Build release | `cargo build --release` |
| Auditoria de dependências | `cargo deny check` / `cargo audit` (ferramenta definida por ADR) |

Na CI e no build de release, `cargo test` e `cargo build` rodam com `--locked` (RNF-020).

Lista final e metodologia de benchmark: [`doc/QUALITY.md`](doc/QUALITY.md). Ambiente do mantenedor: Windows 11 + PowerShell 5.1 (`;` em vez de `&&`).

## 9. Estratégia de testes

Resumo; a casa é [`doc/QUALITY.md`](doc/QUALITY.md).

- `core`, `config`, `animation` e a normalização de `icons` são testáveis sem Windows real (RNF-013 para `core`, `config` e `animation`; RNF-019 para `icons`): teste unitário e de propriedade.
- Integração com APIs do Windows só roda em Windows real; CI futura compila e testa as camadas compartilhadas também em Linux (RNF-019).
- Metas de desempenho viram benchmark com metodologia e relatório (`doc/templates/TEMPLATE-benchmark-report.md`). **Meta não é resultado**: nunca escreva número medido que não foi medido.
- Corrida, retry e falha parcial entram nos testes: a mesma ação duas vezes, evento fora de ordem, config corrompida, reinício do Explorer.

## 10. Design system

Casa: [`doc/DESIGN.md`](doc/DESIGN.md). Resumo: uma barra flutuante única, vidro com fallback, tokens em DIP centralizados e **valores preliminares configuráveis** (dimensões definitivas só com aprovação do mantenedor), ícones em três estilos (Native, Rounded padrão, Glass sob validação), tema prioritário Dark Glass. Sem ativos nem marcas da Apple. Nenhum valor de tamanho fica espalhado pelo código: tudo sai dos tokens.

## 11. Segurança e privacidade

Casa: [`SECURITY.md`](SECURITY.md). Resumo: sem admin, sem injeção, sem telemetria, sem rede por padrão (única exceção: atualização iniciada pelo usuário, ADR-019), logs sem dado pessoal desnecessário, gravação atômica da config, restauração obrigatória da barra nativa se ela for ocultada (ADR-009). Revisão de segurança é feita pelo Opus em tudo que toca `unsafe`, FFI, persistência e entrada externa.

## 12. Dependências

Dependência nova, serviço novo ou troca de versão maior exige **ADR em [`doc/DECISIONS.md`](doc/DECISIONS.md)** (`doc/templates/TEMPLATE-adr.md`), com licença verificada, custo em binário/memória e alternativa descartada. Sem dependência "só por conveniência" que uma biblioteca padrão resolve. Licença incompatível com a MIT (ex.: GPL no binário distribuído) bloqueia a adoção.

## 13. Fluxo de trabalho

- **Graphify primeiro, sempre.** Antes de qualquer implementação (código, refactor, correção ou mudança de doc que dependa do código), consulte o grafo em `graphify-out/`: `graphify query "<pergunta>"`, `graphify path "<A>" "<B>"` ou `graphify explain "<nó>"`, e leia `graphify-out/GRAPH_REPORT.md`. Só depois abra arquivos. Sem `graphify-out/graph.json`, gere o grafo (`/graphify .`) antes de implementar. Brief de subagente que implementa inclui esta regra.
- **Feature nova:** comece em [`doc/templates/feature/README.md`](doc/templates/feature/README.md). Spec (`doc/templates/feature/TEMPLATE-spec-feature.md`) → Definition of Ready → milestone (`TEMPLATE-milestone.md`) → implementação → Definition of Done. A *Definition of Ready* e a *Definition of Done* moram **lá**; aqui só o resumo: spec aprovada, RF/ADR rastreados, riscos e PoCs resolvidos antes de codar; entrega com testes, doc afetada atualizada, quality gates verdes e relatório curto.
- **Quando pular a spec:** só bug, ajuste visual e refactor local que não criam persistência, não tocam decisão fixa nem ADR e cabem numa sessão.
- **PoC:** pergunta técnica bloqueante tem ID `PoC-NN` e casa em [`doc/PLATFORM-INTEGRATION.md`](doc/PLATFORM-INTEGRATION.md). Resultado vira ADR, não código descartado.
- Rastreabilidade: briefing → RF/RNF → spec → ADR → código → teste.

## 14. Registro de decisões

Todas as decisões arquiteturais e de stack vivem em [`doc/DECISIONS.md`](doc/DECISIONS.md) (ADR-001..022; formato em `doc/templates/TEMPLATE-adr.md`). ADR em Proposta ou Pendente **não** autoriza implementar o que ela descreve. Decisão fixa só muda por novo ADR com aval do mantenedor.

## 15. Orquestração de agentes

Modelos permitidos: **Claude Opus** e **Claude Sonnet**, nada além disso (preferência do mantenedor por custo). Passe o modelo explicitamente em toda chamada de subagente.

| Agente | Responsabilidades |
|---|---|
| **Claude Opus** | Product Engineering · arquitetura de software · Tech Lead · decisões arquiteturais e ADRs · avaliação de dependências · análise de viabilidade técnica · revisão de segurança · revisão de performance · definição de contratos · planejamento de tarefas · revisão de implementações críticas (tudo em `platform/windows/`, `unsafe`, threads, persistência) |
| **Claude Sonnet** | Implementação da arquitetura definida · funcionalidades · interface · integrações Windows já desenhadas · testes automatizados · correção de defeitos · refatorações · documentação da implementação |

Fluxo: **Opus especifica** (spec, ADR, handoff) → **Sonnet implementa** → **Opus revisa** o que é crítico. Em ferramenta sem esses modelos: o mais forte planeja e revisa, o intermediário implementa.

Regras de colaboração:

1. **Um agente por área de arquivos por vez.** Conflito de edição é falha de planejamento.
2. Troca de agente ou de sessão usa [`doc/templates/TEMPLATE-handoff.md`](doc/templates/TEMPLATE-handoff.md): o que foi feito, o que falta, decisões, riscos, arquivos tocados.
3. **Mudança arquitetural só via ADR.** Agente de implementação que descobre a necessidade para e abre pedido de ADR; não decide sozinho.
4. Relatório de agente: curto (≤ 40 linhas), com arquivos tocados, decisões, pendências e `[PRECISA ESCLARECER]` abertos. Sem despejar arquivo no relatório.
5. Revisão de código: uma por feature, no fim, não por passo.
6. Checagem que cabe num comando (fmt, clippy, grep) roda direto, sem agente.
7. Agente com contexto muito grande não é retomado: abre-se outro com um brief e o link dos documentos.
8. Nenhum agente aprova a própria mudança crítica.

## 16. Política de alterações na documentação

- O mesmo trabalho que muda comportamento, contrato, ADR, token ou requisito **atualiza a documentação afetada**.
- **Uma casa por fato.** Fora da casa, resuma em até duas linhas e linke; não copie tabelas inteiras. A tabela de casas está em [`doc/README.md`](doc/README.md).
- Mudança relevante entra em [`doc/CHANGELOG.md`](doc/CHANGELOG.md) na seção *Não publicado*, com o porquê.
- Documentação descreve o que **é** decidido e o que **é** planejado; nunca apresenta o planejado como entregue.
- Doc em pt-BR, diagramas em Mermaid, links relativos sem âncora entre arquivos. Briefing original (`doc/BRIEFING.md`) só se altera com pedido do mantenedor.

## 17. Nunca faça (guardrails)

- **Não escrever código, criar `desktop/`, rodar `cargo` ou instalar dependências** antes de a fase correspondente ser autorizada pelo mantenedor.
- **Não fazer commit, push, branch, PR, tag ou release** sem pedido explícito. Alterações ficam no working tree.
- **Não fazer stage em massa** (`git add .`, `-A`, `-u`): arquivo por arquivo. Sem comando destrutivo (`reset --hard`, `clean -fd`, `checkout --`, force push).
- Não usar API não documentada do Windows como caminho principal.
- Não exigir administrador/root; não injetar código em outros processos; não instalar hooks globais invasivos.
- Não adicionar telemetria, envio de dados, atualização automática silenciosa ou qualquer chamada de rede não pedida. A verificação de atualização só roda por clique do usuário ou opt-in desligado por padrão (ADR-019).
- Não inventar: sem origem no briefing, PRD ou ADR vira `[PRECISA ESCLARECER: <pergunta>]`.
- Não introduzir dependência sem ADR.
- Não usar ativos, ícones, nomes ou marcas da Apple.
- Não alterar o arquivo `LICENSE`.
- Não escrever número de benchmark, cobertura ou versão publicada que não exista; não adicionar badges.
- Não apresentar comando `cargo` como funcional antes de existir `desktop/`.
- Não importar nem copiar código da PoC descartada (Slint 1.19.1): ela é só evidência de viabilidade.

## 18. Ao terminar

1. Atualize o grafo se mudou código ou doc: `graphify update .` (código) ou `/graphify --update` (docs e imagens).
2. Rode os quality gates aplicáveis (a partir da Fase 1); na Fase 0, confira links relativos e IDs (RF, RNF, ADR, PoC) nos documentos tocados.
3. Atualize a documentação afetada e o [`doc/CHANGELOG.md`](doc/CHANGELOG.md).
4. Atualize **este arquivo** se uma decisão fixa mudar, uma fase abrir ou fechar, ou um ADR mudar de status.
5. Entregue relatório curto: o que mudou, decisões, riscos, pendências e `[PRECISA ESCLARECER]` novos. Nada de commit sem pedido.
