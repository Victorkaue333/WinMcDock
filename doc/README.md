# Documentação do WinMcDock

Índice central da documentação. Cada fato tem **uma casa**; os demais documentos resumem em poucas linhas e linkam.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Fase 0 é só documentação: nenhum código existe. Tudo que os documentos descrevem é decisão ou plano, nunca funcionalidade entregue. Visão geral do projeto: [`../README.md`](../README.md).

## Documentos

| Documento | O que tem | Quando ler |
|---|---|---|
| [`../README.md`](../README.md) | Apresentação pública, status, roadmap resumido | Primeiro contato |
| [`../PROJECT_CONTEXT.md`](../PROJECT_CONTEXT.md) | Contexto de negócio enxuto | Antes de qualquer tarefa |
| [`BRIEFING.md`](BRIEFING.md) | Problema, oportunidade, público, objetivos, riscos de produto, indicadores | Entender o porquê |
| [`PRD.md`](PRD.md) | RF, RNF (metas), roadmap de fases, marco 0.1.0, backlog da Fase 1 | Definir ou priorizar escopo |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Módulos, camadas, dependências, threads, fluxos, diagramas, estrutura de `desktop/` | Antes de escrever código |
| [`STACK.md`](STACK.md) | Stack aprovada, candidata e proibida; licenças; toolchain | Antes de adicionar dependência |
| [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) | APIs do Windows e Linux, matriz de compatibilidade, fallbacks, PoC-01..19 | Antes de tocar integração com o sistema |
| [`COMPETITIVE-ANALYSIS.md`](COMPETITIVE-ANALYSIS.md) | Análise do Doca (capturas + observação ao vivo): adotar, backlog, rejeitar | Antes de priorizar backlog ou ajustar o Control Center |
| [`DESIGN.md`](DESIGN.md) | Tokens, anatomia, estados, animações, material, estilos de ícone, temas, acessibilidade visual | Antes de qualquer tela ou token |
| [`QUALITY.md`](QUALITY.md) | Estratégia de testes, quality gates, metodologia de benchmark, checklist de review | Antes de testar ou revisar |
| [`../SECURITY.md`](../SECURITY.md) | Política de segurança e privacidade, como reportar | Ao tocar `unsafe`, persistência ou entrada externa |
| [`DECISIONS.md`](DECISIONS.md) | ADR-001..019 | Antes de propor mudança arquitetural |
| [`CHANGELOG.md`](CHANGELOG.md) | Histórico de mudanças (seção *Não publicado*) | Ao fechar um trabalho |
| [`../CLAUDE.md`](../CLAUDE.md) | Instrução completa para agentes de IA | Em toda sessão de agente |
| [`../AGENTS.md`](../AGENTS.md) | Ponto de entrada curto para qualquer ferramenta | Em toda sessão de agente |

## Ordem de leitura sugerida

1. Produto: [`BRIEFING.md`](BRIEFING.md) e [`PRD.md`](PRD.md).
2. Arquitetura: [`ARCHITECTURE.md`](ARCHITECTURE.md).
3. Stack e plataforma: [`STACK.md`](STACK.md) e [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md).
4. Design: [`DESIGN.md`](DESIGN.md).
5. Qualidade: [`QUALITY.md`](QUALITY.md).
6. Segurança: [`../SECURITY.md`](../SECURITY.md).
7. Decisões: [`DECISIONS.md`](DECISIONS.md).

## Uma casa por fato

| Fato | Casa |
|---|---|
| Problema, oportunidade, público, objetivos, riscos de produto, indicadores | [`BRIEFING.md`](BRIEFING.md) |
| RF, RNF, roadmap de fases, marco 0.1.0, backlog da Fase 1 | [`PRD.md`](PRD.md) |
| Módulos, camadas, dependências, threads, fluxos, estrutura `desktop/` | [`ARCHITECTURE.md`](ARCHITECTURE.md) |
| Stack, licenças de dependências, toolchain | [`STACK.md`](STACK.md) |
| APIs Windows e Linux, matriz de compatibilidade, fallbacks, PoCs | [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) |
| Decisões arquiteturais | [`DECISIONS.md`](DECISIONS.md) |
| Tokens, anatomia, estados, animações, ícones, temas | [`DESIGN.md`](DESIGN.md) |
| Testes, quality gates, benchmark, checklist de review | [`QUALITY.md`](QUALITY.md) |
| Segurança e privacidade | [`../SECURITY.md`](../SECURITY.md) |
| Processo de feature, Definition of Ready, Definition of Done | [`templates/feature/README.md`](templates/feature/README.md) |
| Regras para agentes, papéis Opus e Sonnet, guardrails | [`../CLAUDE.md`](../CLAUDE.md) |
| Histórico | [`CHANGELOG.md`](CHANGELOG.md) |

## Templates

Índice: [`templates/README.md`](templates/README.md). Feature nova começa em [`templates/feature/README.md`](templates/feature/README.md).

| Template | Uso |
|---|---|
| [`templates/feature/README.md`](templates/feature/README.md) | Processo de feature: spec, gate (DoR), milestone, execução, DoD |
| [`templates/feature/TEMPLATE-spec-feature.md`](templates/feature/TEMPLATE-spec-feature.md) | Especificação de feature |
| [`templates/feature/TEMPLATE-milestone.md`](templates/feature/TEMPLATE-milestone.md) | Documento de fase ou milestone |
| [`templates/TEMPLATE-adr.md`](templates/TEMPLATE-adr.md) | Decisão arquitetural |
| [`templates/TEMPLATE-handoff.md`](templates/TEMPLATE-handoff.md) | Passagem de trabalho entre agentes |
| [`templates/TEMPLATE-benchmark-report.md`](templates/TEMPLATE-benchmark-report.md) | Relatório de benchmark |
| [`templates/TEMPLATE-bug-report.md`](templates/TEMPLATE-bug-report.md) | Relato de defeito |

## Referências visuais

[`../assets/`](../assets/) guarda as imagens de conceito do mantenedor. A leitura delas (o que vira regra e o que é só ilustrativo) está em [`DESIGN.md`](DESIGN.md), seção 2.1. Não confundir com `desktop/assets/` (futuro), que terá os ícones próprios do app.

## Pastas futuras

Ainda não existem; nascem quando a fase correspondente for autorizada.

| Pasta | Conteúdo |
|---|---|
| `desktop/` | Código Rust da aplicação (Fase 1) |
| `doc/specs/` | Specs de feature; a primeira já existe: [`specs/temas-da-dock.md`](specs/temas-da-dock.md) |
| `doc/milestones/` | Um documento por fase ou milestone |
| `doc/benchmarks/` | Relatórios de benchmark medidos |

## Convenções de documentação

- Idioma: pt-BR com acentuação; termos técnicos consagrados em inglês (Dock, HWND, DPI, tokens).
- Cabeçalho padrão logo abaixo do título: data, mantenedor e fase atual.
- Diagramas em Mermaid, com rótulos simples. Proibido `<` e `>` em rótulos; aspas duplas só envolvendo o rótulo inteiro (ex.: `A["texto"]`).
- Ponto sem decisão: `[PRECISA ESCLARECER: <pergunta>]`, procurável e nunca resolvido por suposição.
- **Metas não são resultados**: número de desempenho é meta até existir relatório medido em `doc/benchmarks/`.
- Nada é descrito como implementado antes de existir código e teste; sem badges.
- Links relativos entre arquivos, sem âncora `#`; pastas futuras são citadas em código, sem link.
- Mudança que altera comportamento atualiza a documentação afetada e o [`CHANGELOG.md`](CHANGELOG.md) no mesmo trabalho.
- WinMcDock não é produto oficial da Apple nem da Microsoft; sem ativos ou marcas da Apple.
