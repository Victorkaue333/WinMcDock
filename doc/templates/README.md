# Templates do WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Modelos para preencher, copiar e versionar. Nenhum deles descreve algo implementado. Os comandos `cargo …`
que aparecem neles são **planejados (Fase 1+)**.

| Template | Quando usar | Onde o preenchido mora |
|---|---|---|
| [`feature/README.md`](feature/README.md) | Processo: spec, gate (Definition of Ready), execução, Definition of Done | não se copia; é a regra |
| [`feature/TEMPLATE-spec-feature.md`](feature/TEMPLATE-spec-feature.md) | Feature nova que cria config, trait da PAL, estado persistido, ou toca decisão fixa | `doc/specs/<slug>.md` (pasta futura) |
| [`feature/TEMPLATE-milestone.md`](feature/TEMPLATE-milestone.md) | Doc-pai de uma fase ou entrega: o que mudou, por arquivo, como verificar, pendências | `doc/milestones/F<fase>-<slug>.md` (pasta futura) |
| [`TEMPLATE-adr.md`](TEMPLATE-adr.md) | Decisão de arquitetura, dependência nova, escolha entre alternativas com custo | registro em [`../DECISIONS.md`](../DECISIONS.md) |
| [`TEMPLATE-handoff.md`](TEMPLATE-handoff.md) | Repasse de trabalho entre agentes (Opus → Sonnet e volta) | junto da milestone ou da spec que o originou |
| [`TEMPLATE-benchmark-report.md`](TEMPLATE-benchmark-report.md) | Registrar uma medição de memória, CPU, GPU, frames, startup ou energia | `doc/benchmarks/<id>.md` (pasta futura) |
| [`TEMPLATE-bug-report.md`](TEMPLATE-bug-report.md) | Defeito encontrado em teste ou uso | issue do repositório ou `doc/` conforme a decisão do mantenedor `[PRECISA ESCLARECER: bugs vivem em issues do GitHub ou em arquivo no repositório?]` |

## O que não tem template (e por quê)

Equivalentes já existem; não se duplicam.

| Necessidade | Onde está |
|---|---|
| Especificação técnica | dentro da spec de feature (arquitetura, contrato interno, persistência) |
| Test plan | seção de critérios de aceite e testes da spec de feature (§14); estratégia geral em [`../QUALITY.md`](../QUALITY.md) |
| Code review | checklist de [`../QUALITY.md`](../QUALITY.md) |
| Dívida técnica | comentário `shortcut: <limite>, <quando melhorar>` no código + seção "Pendências declaradas" da milestone |

## Regras comuns

- `[PRECISA ESCLARECER: <pergunta>]` para todo ponto sem decisão. Nunca escolha por conta própria.
- Resultado de benchmark só entra **medido**. Meta não é resultado.
- Nada de commit, push, branch, PR ou tag sem pedido explícito do mantenedor.
- Links relativos; sem âncora entre arquivos.
