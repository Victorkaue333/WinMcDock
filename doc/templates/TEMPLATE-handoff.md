# Handoff — <título curto>

> Repasse entre agentes (Opus → Sonnet para implementar; Sonnet → Opus para revisão crítica). Um handoff
> por área de arquivos. Regras gerais em [CLAUDE.md](../../CLAUDE.md); processo em
> [`feature/README.md`](feature/README.md).

| Campo | Valor |
|---|---|
| **ID** | H<N> da <spec ou milestone> |
| **De → Para** | <Opus → Sonnet> · <Sonnet → Opus> |
| **Data** | <DD/mmm/AAAA> |
| **Spec / milestone** | `doc/specs/<slug>.md` · `doc/milestones/F<fase>-<slug>.md` (pastas futuras) |

## 1. Objetivo

<Uma frase verificável. O resultado, não a tarefa.>

## 2. Referências (leia antes de começar)

| Tipo | Referência |
|---|---|
| Requisitos | <RF-NNN, RNF-NNN> ([PRD](../PRD.md)) |
| Decisões | <ADR-NNN> ([DECISIONS](../DECISIONS.md)) |
| PoCs | <PoC-NN e resultado, ou "pendente: não implemente além do que a PoC liberou"> |
| Arquitetura / design | [ARCHITECTURE](../ARCHITECTURE.md) · [DESIGN](../DESIGN.md) § <...> |

## 3. Escopo de arquivos

| Permitido (pode criar e editar) | Proibido (não tocar) |
|---|---|
| `desktop/src/<modulo>/...` | <módulos de outro agente, `platform/` se a tarefa é só de núcleo, `LICENSE`, `Cargo.lock` sem dependência aprovada> |

Fora da lista = pergunta ao Opus antes. Um agente por área de arquivos por vez. Mudança arquitetural só
via ADR.

## 4. Contrato a respeitar

<Commands, eventos, traits da PAL, campos de config com versão de schema, tipos públicos: cole ou aponte
a seção da spec. Não mude assinatura sem devolver o handoff.>

Regras fixas:

- `core` sem dependência de SO nem de UI; `cfg(target_os)` e `unsafe` só em `platform/`, com `// SAFETY:`.
- Nada de API não documentada como caminho principal; nada de telemetria, admin, injeção ou alteração
  permanente do sistema.
- Nenhum polling de alta frequência; renderização sob demanda.
- Dependência nova só com ADR aprovado.

## 5. Critérios de aceite

| # | Critério | Como provar |
|---|---|---|
| 1 | DADO <...> QUANDO <...> ENTÃO <...> | <teste, benchmark ou checklist manual> |
| 2 | | |

## 6. Comandos de verificação (planejados, Fase 1+)

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Na CI e no build de release, `cargo test` e `cargo build` rodam com `--locked` (RNF-020).

Adicione os específicos da tarefa (um teste, um benchmark). Teste de plataforma roda em ambiente
compatível; build verde em outro SO não prova Windows. Não rode nada que a fase atual não autoriza.

## 7. Riscos conhecidos

| Risco | O que fazer se acontecer |
|---|---|
| | <parar e devolver com a pergunta; não improvisar> |

## 8. Perguntas abertas

- [PRECISA ESCLARECER: <pergunta>]: <quem responde>

## 9. Regra de git

**Nada de commit, push, branch, PR, tag ou release sem pedido explícito do mantenedor.** Faça stage só
se pedido, arquivo por arquivo. Deixe as mudanças no working tree.

---

## 10. Estado ao devolver (preencher quem executou)

| Item | Estado |
|---|---|
| **Feito** | <lista, com arquivos tocados> |
| **Não feito** | <o que ficou de fora e por quê> |
| **Não provado** | <critérios sem teste/medição, e o ambiente que falta> |
| **Desvios do contrato** | <nenhum, ou o que mudou e por quê> |
| **Atalhos tomados** | <comentários `shortcut:` criados> |
| **`unsafe` novo** | <onde, com o invariante do `// SAFETY:`> |
| **Quality gates** | <resultado de cada comando, ou "não executados: <motivo>"> |
| **Documentação atualizada** | <arquivos> |
| **Próximo passo sugerido** | <...> |

Relatório curto: ≤ 40 linhas. Resultado medido só se foi medido.
