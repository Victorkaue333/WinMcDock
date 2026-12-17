# AGENTS.md — WinMcDock

Ponto de entrada para qualquer agente de IA (Claude Code, Cursor, Codex, Copilot) neste repositório. Diz o que ler, o que nunca fazer e onde o ambiente costuma pegar.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

A instrução completa é o [`CLAUDE.md`](CLAUDE.md) e vale para qualquer ferramenta. Este arquivo resume e aponta; **em divergência, o `CLAUDE.md` prevalece**.

## 1. Onde estamos

WinMcDock é uma Dock desktop nativa em Rust (Windows 11 primeiro, Linux planejado). **Fase 0: só documentação.** Não existe código, `desktop/`, Cargo, build, CI nem release. Nada é implementado até o mantenedor autorizar a Fase 1.

## 2. O que ler e em que ordem

Leia [`CLAUDE.md`](CLAUDE.md) sempre. Antes de implementar, consulte o grafo do Graphify (`graphify query "<pergunta>"`; regra em `CLAUDE.md` §13). Depois, só o que a tarefa pede.

| Vai mexer em | Leia |
|---|---|
| Visão, motivação, público, riscos de produto | [`doc/BRIEFING.md`](doc/BRIEFING.md) · [`PROJECT_CONTEXT.md`](PROJECT_CONTEXT.md) |
| Requisito, prioridade, fase, critério de aceite | [`doc/PRD.md`](doc/PRD.md) |
| Módulos, camadas, threads, fluxos | [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md) |
| Dependência, toolchain, licença | [`doc/STACK.md`](doc/STACK.md) |
| API do Windows ou Linux, fallback, PoC | [`doc/PLATFORM-INTEGRATION.md`](doc/PLATFORM-INTEGRATION.md) |
| Tokens, ícones, estados, animação, tema | [`doc/DESIGN.md`](doc/DESIGN.md) |
| Teste, quality gate, benchmark, checklist de review | [`doc/QUALITY.md`](doc/QUALITY.md) |
| Segurança, privacidade, `unsafe`, persistência | [`SECURITY.md`](SECURITY.md) |
| Decisão arquitetural | [`doc/DECISIONS.md`](doc/DECISIONS.md) · [`doc/templates/TEMPLATE-adr.md`](doc/templates/TEMPLATE-adr.md) |
| **Feature nova** | [`doc/templates/feature/README.md`](doc/templates/feature/README.md) (obrigatório; DoR e DoD moram lá) |
| Passar trabalho a outro agente | [`doc/templates/TEMPLATE-handoff.md`](doc/templates/TEMPLATE-handoff.md) |
| Bug | [`doc/templates/TEMPLATE-bug-report.md`](doc/templates/TEMPLATE-bug-report.md) |
| Histórico | [`doc/CHANGELOG.md`](doc/CHANGELOG.md) |

Índice completo e mapa de "uma casa por fato": [`doc/README.md`](doc/README.md).

## 3. Regras inegociáveis

1. **Nada de código, `desktop/`, `cargo` ou instalação de dependência** antes de a fase ser autorizada pelo mantenedor.
2. **Ponto sem decisão vira `[PRECISA ESCLARECER: <pergunta>]`.** Nunca invente uma escolha.
3. Mudança arquitetural só por ADR; ADR em Proposta ou Pendente não autoriza implementar.
4. Dependência nova exige ADR, com licença verificada (compatível com a MIT).
5. `cfg(target_os)` só em `platform/` e na composição em `application/`; `unsafe` só em `platform/windows/` (e `platform/linux/`), sempre com `// SAFETY:`.
6. `core` não depende de `windows`, `slint` nem de outros módulos do projeto.
7. Sem API não documentada do Windows como caminho principal; sem administrador; sem injeção; sem telemetria.
8. Sem ativos, ícones ou marcas da Apple. Não alterar o `LICENSE`.
9. Metas de desempenho são metas: não escreva número medido que não foi medido. Sem badges.
10. O mesmo trabalho que muda comportamento atualiza a documentação e o [`doc/CHANGELOG.md`](doc/CHANGELOG.md); uma casa por fato, o resto linka.

## 4. Papéis

Modelos usados neste projeto: **Claude Opus** e **Claude Sonnet**, nada além disso. Detalhe e regras de colaboração em [`CLAUDE.md`](CLAUDE.md).

| Papel | Faz |
|---|---|
| **Opus** | Arquitetura, ADRs, avaliação de dependências, viabilidade, revisão de segurança e performance, contratos, planejamento, revisão de código crítico (`platform/windows/`, `unsafe`, threads, persistência) |
| **Sonnet** | Implementa o que está especificado: funcionalidades, UI, integrações já desenhadas, testes, correção de defeitos, refatoração, doc da implementação |

Em ferramenta sem esses modelos: o modelo mais forte planeja e revisa; o intermediário implementa. Um agente por área de arquivos por vez; handoff pelo template.

## 5. Git

- Sem commit, push, branch, PR, tag ou release sem pedido explícito do mantenedor. As alterações ficam no working tree.
- Stage arquivo por arquivo; nunca `git add .`, `-A` ou `-u`.
- Sem comando destrutivo (`reset --hard`, `clean -fd`, `checkout --`, force push, `--no-verify`).
- Quando pedido, Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).

## 6. Armadilhas do ambiente

- Windows 11 + **PowerShell 5.1**: encadeie comandos com `;`, não `&&`. Evite `2>&1` em executável nativo.
- Caminhos do repositório e do usuário têm **espaço**: sempre entre aspas.
- Teste que usa API do Windows (DWM, Shell, Core Audio) só vale em **Windows real**; máquina virtual sem GPU ou CI Linux não prova nada sobre DWM.
- Escrita de arquivo no PowerShell 5.1 pode gravar ANSI: use UTF-8 explícito para a documentação em pt-BR.

## 7. Ao terminar

Confira links relativos e IDs (RF, RNF, ADR, PoC) nos documentos tocados, atualize a documentação afetada e o changelog, e entregue relatório curto com decisões, riscos e pendências. Não faça commit sem pedido.
