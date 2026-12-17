# F<fase> — <título: o que mudou, dito como resultado, não como tarefa>

> Doc-pai da fase/entrega **F<fase>**. **Status: em execução | implementada, não commitada | implementada.**
> Spec: `doc/specs/<slug>.md` (pasta futura) — <ou "sem spec: <por quê>">
> Origem: <quem pediu, quando, com a frase original entre aspas>
> Relação com ADRs: <estende ADR-NNN sem contrariá-lo / abre ADR-NNN / não abre ADR>
> Requisitos fechados: <RF-NNN, RNF-NNN> · Fase de [PRD](../../PRD.md): <0..7>

> Nomeie o arquivo `doc/milestones/F<fase>-<slug>.md` (pasta futura). Uma fase autorizada pelo
> mantenedor pode ter vários documentos de entrega.

---

## O problema, na tela

<O que estava errado ou faltando, do ponto de vista de quem usa. Cite a saída real quando houver
(mensagem de log, captura, medição). Enumere os problemas separados; misturar dois num parágrafo
esconde um deles.>

---

## O que a pesquisa diz (e o que dela entra)

> Opcional. Se houve levantamento externo, é obrigatória: pesquisa que não vira decisão é tempo perdido.

| Padrão observado | Onde aparece | O que entra nesta fase |
|---|---|---|
| | | |
| | | **Fora desta fase**: <por quê>, fica declarado como pendência |

---

## A descoberta que barateou (ou encareceu) tudo

> Opcional. O achado de investigação que mudou o desenho: PoC que provou ou derrubou uma hipótese,
> comportamento do SO que contradisse a documentação, estrutura que já servia. Evita refazer a mesma
> investigação daqui a três meses.

---

## O que foi entregue

### 1. <parte>

<O quê, e a razão de ser assim. Tabela quando houver campos ou opções.>

### 2. <parte>

<...>

---

## Decisões que não são detalhe

**1. <decisão>.** <O que foi escolhido, o que foi descartado, o pior caso de cada lado, e o ADR.>

**2. <decisão>.** <...>

---

## Concorrência, threads e falhas

| Pergunta | Resposta |
|---|---|
| O mesmo evento 2×, ou fora de ordem? | |
| O que cruza thread, e o que bloqueia? | |
| Chamada de SO tem timeout? Cancela no shutdown? | |
| Falha no meio deixa algo pela metade? Quem desfaz? | |
| O erro chega ao log (nunca `catch` vazio)? | |
| Prova | <teste/benchmark, ou **não provado**> |

---

## O que muda, por arquivo

Caminhos relativos a `desktop/` (pasta futura). Marque **novo** ou **alterado**. Módulo sem mudança:
**não tocado nesta fase**.

### `src/core/`

| Arquivo | O quê |
|---|---|
| `src/core/<arquivo>.rs` | <...> — **novo** |
| `src/core/<arquivo>.rs` (teste ao lado) | <o que trava> — **novo** |

### `src/presentation/` e `ui/`

| Arquivo | O quê |
|---|---|
| `src/presentation/<arquivo>.rs` | <...> |
| `ui/<componente>.slint` | <...> |

### `src/animation/`

| Arquivo | O quê |
|---|---|
| | <ou: **não tocado nesta fase**> |

### `src/platform/windows/`

| Arquivo | O quê |
|---|---|
| `src/platform/windows/<arquivo>.rs` | <API usada; todo `unsafe` com `// SAFETY:`> |

### `src/platform/linux/`

| Arquivo | O quê |
|---|---|
| | <ou: **não tocado nesta fase** (Linux entra na Fase 7)> |

### `src/config/`

| Arquivo | O quê |
|---|---|
| `src/config/<arquivo>.rs` | <campo novo, versão do schema, migração> |

### `src/icons/` e `src/diagnostics/`

| Arquivo | O quê |
|---|---|
| | <ou: **não tocado nesta fase**> |

### Testes e benchmarks

| Arquivo | O quê |
|---|---|
| `tests/<arquivo>.rs` | <o que cobre; só roda em Windows? sim/não> |
| `benches/<arquivo>.rs` | <função pura medida> |

### Documentação

[CHANGELOG](../../CHANGELOG.md) · <[PRD](../../PRD.md) § / [ARCHITECTURE](../../ARCHITECTURE.md) /
[DESIGN](../../DESIGN.md) / [DECISIONS](../../DECISIONS.md) ADR-NNN / [CLAUDE.md](../../../CLAUDE.md)>

---

## Como verificar

| # | Critério de aceite | Onde se prova |
|---|---|---|
| 1 | DADO <...> QUANDO <...> ENTÃO <...> | `<arquivo de teste>` ou checklist manual |
| 2 | | |

**Quality gates (planejados, Fase 1+; não executar antes de existir o projeto Rust):**

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Na CI e no build de release, `cargo test` e `cargo build` rodam com `--locked` (RNF-020).

**Manual (Windows real):** <o que só se vê rodando: DPI, multi-monitor, suspensão, Explorer reiniciado>
**Benchmark:** <relatório em `doc/benchmarks/` (pasta futura), modelo em
[`../TEMPLATE-benchmark-report.md`](../TEMPLATE-benchmark-report.md); só se tocou caminho quente>

---

## Pendências declaradas

> O que ficou de fora entra escrito. Pendência implícita vira bug de outro. Atalho tomado no código
> leva comentário `shortcut: <limite>, <quando melhorar>` e aparece aqui.

1. **<pendência>.** <por que ficou fora e o que custaria fazer>
2. **<meta sem medição>.** <o que medir primeiro>
3. **<requisito "não provado">.** <ambiente que falta>

---

## Fontes da pesquisa (<DD/mmm/AAAA>)

- [<título>](<url>)

---

## Anexo: handoff

Cada área de arquivos desta fase tem um handoff preenchido a partir de
[`../TEMPLATE-handoff.md`](../TEMPLATE-handoff.md).

| Handoff | Área de arquivos | Requisitos que fecha | Estado |
|---|---|---|---|
| H1 | `src/core/...` | RF-NNN | feito / não feito / não provado |
| H2 | `src/platform/windows/...` | RF-NNN | |
| H3 | testes + doc afetada | todos | |

A última etapa de cada handoff é **testes + autorrevisão**. Nada de commit sem pedido do mantenedor.
