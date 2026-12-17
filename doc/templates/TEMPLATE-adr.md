# ADR-NNN — <Título: a decisão, dita como afirmação>

> Registre este ADR em [`../DECISIONS.md`](../DECISIONS.md). Numere em sequência (confira o último).
> Decisão fixa só muda com aval do mantenedor. Ponto sem decisão: `[PRECISA ESCLARECER: <pergunta>]`.

| Campo | Valor |
|---|---|
| **Status** | Proposta · Pendente · Aceita · Rejeitada · Substituída por ADR-NNN |
| **Data** | <DD/mmm/AAAA> |
| **Decisores** | <Mantenedor; agente que redigiu (Opus)> |
| **Requisitos afetados** | <RF-NNN, RNF-NNN> |
| **PoCs relacionadas** | <PoC-NN, ou "nenhuma"> |

## Contexto

<O problema e as forças em jogo: requisito, restrição, risco, licença, plataforma. Fatos com fonte
(documentação oficial, PoC, medição). Sem história de investigação.>

## Decisão

<Uma ou duas frases afirmativas: "Adotamos X para Y". Depois, o que isso implica de concreto: módulos,
camadas, dependências, onde `unsafe`/`cfg` ficam.>

## Alternativas consideradas

| Alternativa | Vantagens | Desvantagens | Motivo da rejeição |
|---|---|---|---|
| <escolhida> | | | (escolhida) |
| <alternativa 1> | | | |
| <alternativa 2> | | | |

## Consequências

**Positivas**

- <...>

**Negativas**

- <...>

**Riscos**

| Risco | Impacto | Mitigação |
|---|---|---|
| | | |

## Validação

O que prova a decisão. Status `Aceita` exige evidência; `Proposta` lista o que falta.

| Prova | Tipo | Resultado |
|---|---|---|
| <PoC-NN / benchmark / teste> | PoC · benchmark · teste · revisão de licença | <medido, ou "pendente"> |

> Número só entra medido. Meta não é resultado.

## Revisitar quando

- <gatilho objetivo: PoC reprovada, meta de RNF não atingida, nova versão da dependência, mudança de licença,
  nova plataforma>
