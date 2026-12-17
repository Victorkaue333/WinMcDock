# Como nasce uma feature no WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation
> Status: **proposta** · Guardrails: [CLAUDE.md](../../../CLAUDE.md) · Requisitos: [PRD.md](../../PRD.md) · Decisões: [DECISIONS.md](../../DECISIONS.md)

Este diretório tem o **processo** e os **dois templates** que toda feature nova percorre. Vale para
humano e para agente de IA: o template é escrito para ser preenchido pelos dois. Os demais templates
(ADR, handoff, benchmark, bug) estão em [`../README.md`](../README.md).

Nada aqui descreve funcionalidade implementada. Na Fase 0 não existe código; os comandos `cargo …`
citados são **planejados (Fase 1+)**.

---

## A base: engenharia de software + desenvolvimento de produto

Toda seção da spec existe porque uma das disciplinas exige, e **as duas valem sempre**: feature bem
construída que ninguém usa é desperdício; feature desejada e mal construída vira dívida que trava as próximas.

| Disciplina | O que ela cobra | Onde entra |
|---|---|---|
| **Engenharia de software** | requisito verificável antes do código (EARS), NFR com número, contrato interno fechado, alternativa rejeitada, teste que prova o critério, rollout com rollback | §5, §6, §9, §10, §12, §14, §15 |
| **Desenvolvimento de produto** | para quem, qual dor, qual hipótese, como se mede, custo de não fazer, alcance × esforço, o que fica **fora** | §2, §2.1, §13 |
| **Design de sistema** | os quatro diagramas: o desenho revela a lacuna que o texto esconde | §7.1, §8.1, §9.1, §11.1 |
| **Contexto deste projeto** | aplicação nativa sem web runtime, `unsafe` só em `platform/`, capacidades por plataforma, renderização sob demanda, local-first sem telemetria | §0 Constituição, §4, §6 |

A última linha é a que mais se ignora: **teoria genérica não serve sozinha**. Prática que exige polling
de alta frequência, API não documentada como caminho principal ou runtime web **não entra**, por mais
popular que seja. Toda referência externa passa pelo filtro do §0 antes de virar decisão.

Quando engenharia e produto discordam (o certo custa três semanas, o desejado cabe em três dias), a
spec **declara o conflito** no §17 e o mantenedor decide. Escolher em silêncio é a única saída proibida.

---

## Papéis

| Papel | Faz | Não faz |
|---|---|---|
| **Claude Opus** | escreve spec, ADR e handoff; define contrato; avalia dependência; revisa de forma crítica (`platform::windows`, `unsafe`, threads, persistência) | implementar: especifica, decide e revisa; a implementação é do Sonnet via handoff |
| **Claude Sonnet** | implementa a arquitetura definida, UI, integrações já desenhadas, testes, correções, doc da implementação | decidir arquitetura; abrir dependência nova; ampliar escopo do handoff |
| **Mantenedor** | dá o aval do gate; resolve `[PRECISA ESCLARECER]`; autoriza início de fase; pede commit | — |

Fluxo: Opus especifica → Sonnet implementa → Opus revisa. Um agente por área de arquivos por vez.
Mudança arquitetural só via ADR. O repasse usa [`../TEMPLATE-handoff.md`](../TEMPLATE-handoff.md).
Regras completas em [CLAUDE.md](../../../CLAUDE.md).

---

## Os três estágios

| Estágio | Artefato | Onde vive | Status |
|---|---|---|---|
| **1. Spec** | o que a feature é, por quê, e como fica na arquitetura | `doc/specs/<slug>.md` (pasta futura) | `proposta` |
| **2. Gate** | aval do mantenedor (Definition of Ready fechada) | — | vira `aprovada` |
| **3. Execução** | doc-pai da fase/entrega + handoffs + código + testes | `doc/milestones/F<fase>-<slug>.md` (pasta futura) | `implementada` |

A spec **não morre** quando a execução abre: continua sendo a resposta para *"por que isso é assim?"*.
O doc da milestone responde *"o que de fato entrou"*. Gêneros diferentes; os dois ficam.

### Estágio 1: Spec

Copie [`TEMPLATE-spec-feature.md`](TEMPLATE-spec-feature.md) para `doc/specs/<slug>.md`.

Regras que não são estilo:

- **Não inventar.** Toda feature rastreia ao [BRIEFING](../../BRIEFING.md) ou ao [PRD](../../PRD.md)
  (`RF-NNN`). Ponto sem origem vira `[PRECISA ESCLARECER: <a pergunta>]`, **nunca** escolha própria. O
  marcador é literal e procurável (`grep -rn "PRECISA ESCLARECER" doc/`); spec com marcador aberto
  **não passa no gate**.
- **Não decidir stack nova sozinho.** Dependência ou serviço novo = ADR em [DECISIONS.md](../../DECISIONS.md)
  (modelo em [`../TEMPLATE-adr.md`](../TEMPLATE-adr.md)). A spec propõe; o ADR decide.
- **Evidência com âncora.** Afirmação sobre código existente leva `caminho/arquivo.rs:linha`; sobre
  comportamento do SO, leva a página da documentação oficial ou a PoC que provou. Sem âncora é opinião.
- **Objetivos E não-objetivos.** O "fora de escopo" impede a feature de crescer no meio da implementação.
- **Plataformas e capacidades declaradas** (§4): o que a feature faz em Windows 11, X11, Wayland KDE e
  Wayland GNOME, e o fallback quando a capacidade falta. Não presumir equivalência entre plataformas.
- **Os quatro diagramas**, quando a feature tem tela ou fluxo: **wireframe** (§7.1), **sequência**
  (§8.1), **estado** (§9.1) e **fluxograma** do usuário (§11.1), em `mermaid`. `N/A` com motivo é
  aceito; em branco não é.
- **Produto junto com engenharia** (§2.1): persona, dor, hipótese, como se mede, custo de não fazer.
- **Concorrência e threads** respondidas por escrito no §8 (quem é dono do estado, o que cruza thread, o
  que acontece se o mesmo evento chegar duas vezes).

### Estágio 2: Gate (Definition of Ready)

A spec só vira execução quando **todas** as linhas abaixo são verdade:

- [ ] Zero `[PRECISA ESCLARECER]` aberto.
- [ ] §0 Constituição conferida: nenhuma linha "não" sem justificativa e aval do mantenedor.
- [ ] **Os quatro diagramas presentes** (wireframe, sequência, estado, fluxograma) ou `N/A` **com o
      motivo escrito**. Feature só de núcleo não tem wireframe; feature sem estado novo ainda desenha o
      estado dos tipos que reusa, porque é o desenho que prova o reuso.
- [ ] **Fluxograma bate com os RF nos dois sentidos:** todo ramo tem requisito, todo requisito aparece
      em ramo. Ramo órfão = requisito faltando; requisito sem ramo = requisito fantasma.
- [ ] §2.1 preenchido: persona, dor, hipótese, como se mede, alcance × esforço. "Não dá para medir
      ainda" passa; campo vazio não.
- [ ] Cada requisito tem ao menos um critério de aceite DADO/QUANDO/ENTÃO que o verifica.
- [ ] Cada NFR aplicável tem **limiar numérico** e a medida ou teste que o cobre (benchmark em
      [QUALITY.md](../../QUALITY.md)). NFR sem verificação é só documentação.
- [ ] **Plataformas e capacidades** (§4) preenchidas, com fallback por plataforma ou `Indisponível`
      justificado. Dependência de PoC aponta o `PoC-NN` de [PLATFORM-INTEGRATION.md](../../PLATFORM-INTEGRATION.md).
- [ ] **Contrato interno fechado** (§10): Commands, eventos, traits da PAL e campos de config com
      versão de schema, antes de a implementação começar.
- [ ] Fronteira de módulos respeitada: `core` sem SO/UI; `cfg(target_os)` e `unsafe` só em `platform/`.
- [ ] Dependência nova → ADR aberto (pode estar `Proposta`, mas existe).
- [ ] Requisito rastreado a `RF-NNN` do PRD e, quando houver, ao `ADR-NNN`.

### Estágio 3: Execução

1. Doc-pai a partir de [`TEMPLATE-milestone.md`](TEMPLATE-milestone.md), em
   `doc/milestones/F<fase>-<slug>.md` (pasta futura).
2. Handoffs Opus → Sonnet com [`../TEMPLATE-handoff.md`](../TEMPLATE-handoff.md): um por área de arquivos.
3. **Cada tarefa aponta os requisitos que fecha.** Rastreabilidade nos dois sentidos: requisito →
   tarefa, tarefa → requisito. Permite responder "isso ficou pronto?" sem reler o diff.
4. Entrega: código + testes + doc afetada + `doc/CHANGELOG.md` juntos. **Nada de commit, push, branch,
   PR ou tag sem pedido explícito do mantenedor.**
5. Revisão crítica do Opus antes de declarar pronto, quando tocar `platform::windows`, `unsafe`,
   threads ou persistência. Checklist em [QUALITY.md](../../QUALITY.md).

### Definition of Done

- [ ] Todos os critérios de aceite verdes, cada um com o teste que o prova (ou "não provado" declarado).
- [ ] Quality gates planejados verdes (Fase 1+): `cargo fmt --all -- --check` ·
      `cargo clippy --all-targets --all-features -- -D warnings` · `cargo test --all-targets` ·
      `cargo build --release` (na CI e no release, `cargo test` e `cargo build` com `--locked`, RNF-020). Build verde em outro SO **não** comprova compatibilidade com Windows.
- [ ] Teste de plataforma rodou em ambiente compatível (Windows real para `platform::windows`).
- [ ] Todo `unsafe` revisado: bloco mínimo, `// SAFETY:` com o invariante, só em `platform/`.
- [ ] Capacidades e fallback por plataforma declarados em código (`Capabilities`) e na doc.
- [ ] Sem regressão das metas de performance quando o trabalho toca caminho quente (animação, layout,
      renderização, ícones): benchmark comparado com a baseline, resultado **medido** em
      `doc/benchmarks/` (pasta futura), nunca estimado.
- [ ] Doc afetada atualizada (PRD, ARCHITECTURE, DESIGN, PLATFORM-INTEGRATION, STACK conforme o caso) e
      [CHANGELOG.md](../../CHANGELOG.md) com o **porquê**, não só o quê.
- [ ] ADR criado ou atualizado se a entrega mexeu em decisão ou dependência.
- [ ] Pendências declaradas no doc-pai: o que ficou de fora entra escrito, nunca implícito.
- [ ] Nenhum commit feito sem pedido; estado final descrito no handoff devolvido.

---

## Quando pular o estágio 1

Spec completa custa caro e nem tudo merece. Pule direto para a execução (milestone ou handoff simples)
quando **as quatro** valem:

- não cria tipo de config, campo persistido nem trait da PAL;
- não toca decisão fixa nem abre ADR;
- não adiciona dependência;
- cabe em uma sessão de trabalho.

Correção de bug, ajuste visual e refactor local entram aqui. Na dúvida, escreva a spec: ela é barata
comparada a descobrir o buraco no meio da implementação.

---

## Por que este formato

O que se repete nos processos que funcionam, e o que entra aqui:

| Padrão | Onde aparece | O que entra aqui |
|---|---|---|
| Contexto · Objetivos **e não-objetivos** · Design · **Alternativas** · Segurança · Testes & rollout | design docs de grandes empresas, RFCs do Fuchsia | esqueleto da spec (§1–§13) |
| **`[NEEDS CLARIFICATION]`**: o agente sinaliza falta em vez de inventar | GitHub Spec Kit | `[PRECISA ESCLARECER]`, gate bloqueante |
| **Constitution check** antes do design e de novo depois | GitHub Spec Kit | §0 Constituição |
| **EARS**: `QUANDO <evento> O SISTEMA DEVE <comportamento>` | AWS Kiro | forma dos RF (§5) |
| Cada tarefa **mapeia de volta** a um requisito | AWS Kiro | rastreabilidade e Definition of Done |
| NFR com **limiar numérico** e lugar no plano de teste | checklists de NFR | §6, com categorias de aplicação desktop |
| Critério de aceite Given/When/Then, numerado e testável | BDD / Gherkin | §14 |
| DoR (posso começar?) ≠ AC (terminei?) | Scrum | estágio 2 e Definition of Done |
| **Diagrama junto do texto**: sequência para a chamada, estado para o ciclo de vida, fluxograma para a decisão | UML / C4 | §8.1, §9.1, §11.1, em `mermaid` (texto no diff, não imagem morta) |
| Wireframe de baixa fidelidade **antes** do pixel | prática de design de produto | §7.1; cor e medida saem de [DESIGN.md](../../DESIGN.md) |

O que **não** foi copiado: separar spec, plano e tarefas em três arquivos. Um doc por estágio, dois
estágios; três arquivos por feature viram três arquivos desatualizados.

### Fontes externas

- [Software Engineering RFC and Design Doc Examples and Templates, Pragmatic Engineer](https://newsletter.pragmaticengineer.com/p/software-engineering-rfc-and-design)
- [Spec-driven development with AI, GitHub Blog](https://github.blog/ai-and-ml/generative-ai/spec-driven-development-with-ai-get-started-with-a-new-open-source-toolkit/)
- [`github/spec-kit`: spec-template.md e plan-template.md](https://github.com/github/spec-kit/tree/main/templates)
- [Feature Specs, Kiro Docs (EARS)](https://kiro.dev/docs/specs/feature-specs/)
- [RFC best practices, Fuchsia](https://fuchsia.dev/fuchsia-src/contribute/governance/rfcs/best_practices)
