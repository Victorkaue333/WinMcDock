# <Nome da feature> — spec

> Criado: <DD/mmm/AAAA> · Autor: <nome ou agente> · Status: **proposta** | aprovada | implementada
> Origem: <pedido de quem, quando, com a frase original entre aspas quando houver>
> Requisitos: [PRD](../../PRD.md) `RF-NNN`, `RNF-NNN` · Decisões relacionadas: <ADR-NNN, ADR-NNN> · PoCs: <PoC-NN>
> Fase/milestone: <F<fase> quando aprovada, senão "a definir">

<Um parágrafo. O que a feature faz e para quem, sem jargão de implementação. Se não couber em um
parágrafo, a feature está grande demais para uma spec só.>

---

## 0. Constituição (gate: preencher ANTES de desenhar, reconferir DEPOIS)

| Regra fixa | Esta feature respeita? | Nota |
|---|---|---|
| Aplicação nativa, sem web runtime (nenhuma tecnologia proibida do STACK: WebView, Chromium embarcado, Node como runtime, backend HTTP local) | sim / **não** | |
| Nenhuma tecnologia proibida do [STACK](../../STACK.md) | sim / **não** | |
| `cfg(target_os)` e `unsafe` só em `platform/` (e a composição em `application/`); todo `unsafe` com `// SAFETY:` | sim / **não** | |
| `core` sem dependência de SO nem de UI | sim / **não** | |
| Nenhuma API não documentada como caminho principal (documentada primeiro; o resto só como fallback opcional, com ADR) | sim / **não** | |
| Sem admin/root, sem injeção em outros processos, sem telemetria, sem alteração permanente do sistema | sim / **não** | |
| Renderização sob demanda, sem polling de alta frequência, sem timer em repouso (ADR-007) | sim / **não** | |
| Capacidades e fallback declarados por plataforma (§4); a UI só oferece o que a plataforma suporta | sim / **não** | |
| Dependência ou serviço novo tem ADR | sim / **não** | |
| Rastreia a [BRIEFING](../../BRIEFING.md) / [PRD](../../PRD.md) (`RF-NNN`) | sim / **não** | |

**Violação exige justificativa:**

| O que fura | Por que é necessário | Alternativa rejeitada e por quê | Aval |
|---|---|---|---|
| | | | Mantenedor |

> Sem linha aqui e sem `[PRECISA ESCLARECER]` aberto, a spec pode ir ao gate.

### 0.1 Diagramas obrigatórios

Feature com **tela** ou com **fluxo** (mais de um passo, de um ator ou de uma thread) entrega **os
quatro** diagramas abaixo. Texto corrido não substitui: diagrama é o formato em que a lacuna aparece
antes da implementação (ramo sem saída, estado sem tela, mensagem que ninguém trata).

| # | Diagrama | Seção | Formato | Responde |
|---|---|---|---|---|
| 1 | **Wireframe** da Dock/tela, com os estados | §7.1 | bloco ASCII ou `mermaid` | onde cada coisa fica e o que muda por estado |
| 2 | **Sequência** (UI thread / core / platform thread / worker / SO) | §8.1 | `mermaid sequenceDiagram` | quem chama quem, em que ordem, em que thread, e onde falha |
| 3 | **Estado** do componente ou do ciclo de vida | §9.1 | `mermaid stateDiagram-v2` | estados, transições, e qual evento dispara cada uma |
| 4 | **Fluxograma** do usuário | §11.1 | `mermaid flowchart TD` | decisões, erros e saídas da jornada |

Regras:

- **Mermaid é o padrão** (renderiza no GitHub, é texto no diff). ASCII só no wireframe.
- **N/A é permitido, em branco não.** Feature só de núcleo não tem wireframe: escreva
  `N/A — sem superfície de tela`. Feature sem estado novo ainda desenha o estado do que ela reusa.
- O diagrama descreve **o desenho proposto**, não o código de hoje (o que existe vai no §1, com âncora).
- Fluxograma com ramo que nenhum RF do §5 cobre = falta requisito. RF que não aparece em ramo =
  requisito fantasma. O gate confere os dois sentidos.

---

## 1. O problema, na tela

<O que dói hoje, do ponto de vista de quem usa a Dock. Não comece pela solução.>

Evidência, com âncora obrigatória (`caminho/arquivo.rs:linha`, página da documentação oficial ou
`PoC-NN`):

### 1.1 <sintoma>

<descrição + âncora>

### 1.2 <sintoma>

<...>

> Se a investigação revelar problema que existe **independente** desta feature, escreva aqui e diga se
> é pré-requisito ou trabalho separado.

---

## 2. Objetivo e não-objetivos

**Objetivo:** <uma frase, verificável>

**Não-objetivos** (o que esta feature explicitamente NÃO faz):

- <...> — <por quê>
- <...> — <por quê>

### 2.1 Produto: a quem serve e como se mede

Engenharia responde *como fazer*; produto responde *se vale fazer*.

| | |
|---|---|
| **Persona** | <quem usa: pessoa que alterna muito entre apps · pessoa com vários monitores · pessoa que quer o desktop mais limpo · pessoa que usa teclado e leitor de tela · ...> |
| **Dor** | <a frase que a pessoa diria, não o recurso que falta> |
| **Hipótese** | <acreditamos que MUDANÇA faz PERSONA fazer COMPORTAMENTO, e saberemos que deu certo quando SINAL> |
| **Como se mede** | <medida local verificável: benchmark, teste, checklist manual. Sem telemetria: "não dá para medir ainda" é resposta válida, "não pensamos" não> |
| **Custo de não fazer** | <o que continua acontecendo se isto ficar para depois> |
| **Alcance × esforço** | <quantas pessoas/configurações toca × dias de trabalho: a razão que ordena a fila> |

---

## 3. Rastreabilidade

| Origem | Referência |
|---|---|
| Briefing | [BRIEFING](../../BRIEFING.md) § <...> |
| Requisitos | `RF-NNN` (<nome>), `RNF-NNN` ([PRD](../../PRD.md)) |
| Decisões | `ADR-NNN` ([DECISIONS](../../DECISIONS.md)) |
| PoCs | `PoC-NN` ([PLATFORM-INTEGRATION](../../PLATFORM-INTEGRATION.md)) |
| Referência visual | [DESIGN](../../DESIGN.md) § <...> (tokens, estados, animação) |
| Fase anterior | `doc/milestones/F<fase>-*.md` (pasta futura) |

Se a feature **não** consta no PRD: dizer aqui, propor o `RF-NNN` novo e prever o ajuste do PRD na
mesma entrega. Feature sem origem não entra.

---

## 4. Plataformas e capacidades

Não presumir equivalência. Preencha **toda** célula: `Suportado`, `Degradado (<como>)` ou
`Indisponível (<por quê>)`. Dependência de pesquisa aponta o `PoC-NN`.

| Capacidade usada | Windows 11 (22H2+) | Linux X11 | Linux Wayland KDE Plasma | Linux Wayland GNOME | Fallback / PoC |
|---|---|---|---|---|---|
| <ex.: janela sobreposta sem foco> | | | | | |
| <ex.: blur atrás da janela> | | | | | |

- **Fase de entrega por plataforma:** <Windows na Fase N; Linux só na Fase 7, ou "não se aplica">
- **Trait da PAL envolvida:** <área de `platform/mod.rs`>, ou "nenhuma nova"
- **O que a UI faz quando a capacidade é `Indisponível`:** <esconde, desabilita com explicação, ...>

---

## 5. Requisitos funcionais

Formato **EARS**: `QUANDO <evento/condição> O SISTEMA DEVE <comportamento observável>`. Um
comportamento por linha, sem "e" escondendo dois requisitos. Numere `RF-<FEAT>-01` (requisito local da
feature) e diga a qual `RF-NNN` do PRD ele serve.

| # | Requisito | Prioridade | RF do PRD |
|---|---|---|---|
| RF-<FEAT>-01 | QUANDO <...> O SISTEMA DEVE <...> | Deve | RF-NNN |
| RF-<FEAT>-02 | ENQUANTO <estado> O SISTEMA DEVE <...> | Deveria | RF-NNN |
| RF-<FEAT>-03 | SE <condição de erro> ENTÃO O SISTEMA DEVE <...> | Deve | RF-NNN |

Prioridade: **Deve / Deveria / Poderia / Pesquisa** (Pesquisa = depende de PoC que prove viabilidade).

**Casos de borda** (responda cada um ou marque como fora de escopo):

- primeiro uso, sem config ou com config corrompida;
- nenhum app / nenhuma janela / lista com 50 itens;
- monitor desconectado no meio da operação, DPI misto, coordenadas negativas;
- Explorer reiniciado (`TaskbarCreated`), sessão bloqueada, suspensão e retomada;
- o mesmo evento duas vezes, ou dois eventos fora de ordem;
- app alvo que não responde, ou que exige elevação;
- tema claro/escuro/alto contraste trocado em execução.

> Ponto sem origem e sem decisão: `[PRECISA ESCLARECER: <a pergunta exata>]`. **Não escolha por conta
> própria.**

---

## 6. Requisitos não funcionais

Marque N/A o que não se aplica, mas marque. Todo item aplicável precisa de **número** e de **como se
verifica**. Os números abaixo são **metas**, nunca resultados; resultado só vem de medição
([QUALITY](../../QUALITY.md)).

| Categoria | Requisito (com limiar) | Como se verifica |
|---|---|---|
| Memória | ex.: Working Set em repouso entre 20 e 50 MB (RNF-001); sem crescimento > 10% em 72 h | benchmark + soak |
| CPU | ex.: média < 0,5% de um núcleo em 10 min sem interação (RNF-002) | benchmark |
| GPU e frames | ex.: ≥ 60 FPS na animação; GPU ~0% em repouso; sem frame sem animação ativa (RNF-003/004) | benchmark + contador de frames |
| Startup | ex.: processo → Dock visível < 1 s em cold start release (RNF-005) | benchmark |
| Responsividade | ex.: hover no próximo frame; clique → ação < 100 ms; UI nunca bloqueia em chamada de SO (RNF-006) | teste + trace |
| Energia | ex.: zero timer de alta frequência, zero wakeup em repouso (RNF-017) | análise de wakeups + review |
| DPI | ex.: 100–300%, escalas mistas, coordenadas negativas (RNF-015) | teste manual + testes de layout |
| Multi-monitor | ex.: conectar/desconectar/mudar de primário sem crash | teste manual |
| Acessibilidade | foco visível, teclado, contraste, escala de texto, alto contraste, redução de movimento, UI Automation (RNF-011) | checklist de [DESIGN](../../DESIGN.md) |
| Recuperação | ex.: config corrompida → backup/padrão; crash não deixa barra nativa oculta (RNF-016) | teste de falha injetada |
| Segurança e privacidade | sem admin, sem injeção, nenhum dado sai da máquina (RNF-008/009) | review + [SECURITY](../../../SECURITY.md) |
| Observabilidade | o que loga (`tracing`), nível, sem dado pessoal desnecessário (RNF-014) | review |
| Degradação | o que a UI mostra quando a capacidade é Degradada/Indisponível | teste |
| Offline | funciona sem internet (RNF-018) | teste |

---

## 7. Telas e estados

**Onde monta:** <módulo `desktop/src/presentation/...` e componente `desktop/ui/...`>
**Onde NÃO aparece:** <monitores, estados de tela cheia, modos>

| Estado visual | O que aparece |
|---|---|
| Default | |
| Hover / Pressed / Focused | |
| Running / Active / Attention | |
| Disabled / Loading / Launching | |
| Dragging / Hidden | |
| Vazio / primeiro uso | <estado vazio ensina o que a coisa faz> |
| Erro | <mensagem + caminho de saída, nunca beco sem saída> |

**Interação:** <clique, teclado, foco, gestos, o que persiste e sob qual campo de config>

### 7.1 Wireframe: diagrama 1 de 4 (obrigatório; `N/A — sem superfície de tela` se for só núcleo)

Baixa fidelidade: caixa, rótulo e hierarquia. Cor, medida e animação saem de [DESIGN](../../DESIGN.md).
Desenhe o estado **normal** e o que tem mais chance de ser esquecido (vazio, erro, magnificado).

```text
┌──────────────────────────────────────────────────────────────────┐
│  (  Iniciar ) ( Pesquisa ) │ app1 app2 app3 │ app4• │ ... │ 14:32 │
└──────────────────────────────────────────────────────────────────┘
   • = indicador de execução

Magnificado (hover no app3): app3 maior, vizinhos escalonados.
Vazio: <o que ocupa o lugar e qual ação oferece>
```

Diga o que muda por DPI, tema e monitor, ou declare que é igual.

---

## 8. Arquitetura: onde isso encaixa

**Módulos tocados** (`desktop/src/<modulo>/`): `core` · `presentation` · `animation` · `platform/windows` ·
`platform/linux` · `config` · `icons` · `diagnostics` · `ui/` — <marque os que mudam e por quê>

**Módulo novo ou existente?** <módulo novo é custo, reuso é preferível>

**Dependências entre camadas respeitadas?** `core` sem dependência de ninguém; `animation` e `config` só
de `core`; `platform` implementa traits; `presentation` liga `core` + `animation` + UI.

**Threads e concorrência** (obrigatório responder):

| Pergunta | Resposta |
|---|---|
| Quem é dono do estado? | <thread/módulo único> |
| O que cruza thread, e por qual canal? | <mensagens por canal; para a UI via `invoke_from_event_loop`> |
| Algo bloqueia a thread de UI? | <não; chamada de SO vai para a thread de plataforma ou worker> |
| O mesmo evento chegando 2× ou fora de ordem? | <idempotência, versão, descarte do obsoleto> |
| Como cancela / faz timeout? | <timeout em chamada de SO, cancelamento no shutdown> |
| Shutdown no meio da operação? | <o que fica pela metade; compensação> |
| COM / STA | <inicialização por thread, quando aplicável> |

**Interruptor:** <opção de config que liga/desliga, default, e o que acontece desligado. Capacidade
experimental nasce desligada.>

### 8.1 Sequência: diagrama 2 de 4 (obrigatório)

Um participante por **thread ou processo real**, não por struct. Desenhe o caminho feliz **e** ao menos
um `alt` de falha (chamada de SO falhou, janela sumiu no meio, capacidade indisponível). Marque o que é
assíncrono (`-->>`).

```mermaid
sequenceDiagram
    actor P as Pessoa
    participant UI as Thread de UI
    participant C as Core
    participant PL as Thread de plataforma
    participant W as Worker
    participant SO as Sistema operacional

    P->>UI: ACAO
    UI->>C: Command
    C->>C: valida e reduz estado
    alt capacidade indisponivel
        C-->>UI: estado degradado
        UI-->>P: o que a tela mostra
    else suportado
        C->>PL: pedido de efeito
        PL->>W: trabalho bloqueante
        W->>SO: chamada com timeout
        SO-->>W: resultado ou erro
        W-->>C: evento
        C-->>UI: novo estado
        UI-->>P: redesenha so se mudou
    end
```

---

## 9. Persistência e estado

**Persiste algo?** sim / **não**: <se não, o estado vive só em memória e some ao fechar>

| Campo de config / arquivo | Tipo | Padrão | Validação | Nota |
|---|---|---|---|---|
| `<secao>.<campo>` | | | | |

- **Versão do schema:** <versão atual → nova; migração de config antiga; o que acontece com campo
  desconhecido>
- **Gravação:** atômica (arquivo temporário no mesmo diretório + flush + rename) com backup `.bak`
- **Config corrompida / ausente:** <backup → padrão; o erro chega ao log, nunca `catch` vazio>
- **Cache:** <o que é cache, onde, invalidação, limite de tamanho>
- **Retenção:** <o que expira e quem apaga>
- **Caminhos:** Windows `%APPDATA%\WinMcDock\` e `%LOCALAPPDATA%\WinMcDock\`; Linux XDG Base Directory

### 9.1 Estado: diagrama 3 de 4 (obrigatório)

Ciclo de vida do componente ou da entidade que a feature cria ou altera (estado de um ícone, de uma
janela rastreada, da Dock, de uma conexão com o SO). Cada transição leva o **evento** que a dispara. Todo
estado tem saída, inclusive o de erro.

```mermaid
stateDiagram-v2
    [*] --> Ocioso
    Ocioso --> Carregando: evento INICIO
    Carregando --> Pronto: sucesso
    Carregando --> Erro: falha ou timeout
    Erro --> Carregando: nova tentativa com limite
    Erro --> Ocioso: desistir
    Pronto --> Ocioso: evento FIM
    Pronto --> [*]: encerramento
```

---

## 10. Contrato interno

Não há API de rede. O contrato é entre módulos, e fecha **antes** da implementação.

| Item | Definição |
|---|---|
| **Commands** (UI → core) | <nome, campos, validação, resposta/erro> |
| **Eventos** (plataforma/core → UI) | <nome, payload, quem emite, quem consome, idempotência> |
| **Traits da PAL** (`platform/mod.rs`) | <trait, métodos mínimos, `Capabilities` envolvidas; trait nasce quando a 2ª implementação é planejada> |
| **Config** | <campos novos, versão do schema, migração> |
| **Tipos públicos** | <tipos novos em `core`, sem dependência de SO/UI> |
| **Erros** | <variantes e o que a UI mostra em cada uma> |
| **Compatibilidade** | <quebra config antiga? migra como?> |

---

## 11. Fluxo ponta a ponta

```text
1. pessoa <ação>
2. UI emite Command <...>
3. core valida <...> e recusa com <erro> quando <...>
4. plataforma executa <...> (thread/worker)
5. evento volta; core reduz o estado
6. presentation atualiza o modelo; a UI redesenha só se mudou
```

### 11.1 Fluxograma: diagrama 4 de 4 (obrigatório)

A jornada de quem usa, com as **decisões** e as **saídas**. Todo losango tem os dois ramos, e todo ramo
termina em estado visível. Os casos de borda do §5 aparecem aqui como ramo, não como parágrafo.

Proibido `<` e `>` em rótulos; aspas duplas só envolvendo o rótulo inteiro (ex.: `A["texto"]`). Use NOME_EM_CAIXA_ALTA como lacuna.

```mermaid
flowchart TD
    A[ENTRADA: acao da pessoa ou evento do SO] --> B{Capacidade suportada?}
    B -- nao --> B1[/Estado degradado ou oculto, integro/]
    B -- sim --> C{Config valida?}
    C -- nao --> C1[/Usa padrao e registra no log/]
    C -- sim --> D[Executa em worker]
    D --> E{Tem resultado?}
    E -- nao --> E1[/Estado vazio com acao que ensina/]
    E -- sim --> F[Atualiza estado]
    F --> G{SO respondeu a tempo?}
    G -- sim --> H[/Confirmacao visual/]
    G -- nao --> I[/Erro com caminho de saida/]
```

Confira contra o §5: ramo sem RF = requisito faltando; RF sem ramo = requisito fantasma.

---

## 12. Alternativas consideradas

| Alternativa | Por que foi rejeitada |
|---|---|
| <a óbvia que alguém vai perguntar> | <o custo real> |
| <a mais simples> | <o que ela não resolve> |
| <a que usa API não documentada ou dependência nova> | <risco e ADR necessário> |

> Seção obrigatória. Spec sem alternativa rejeitada normalmente não considerou nenhuma.

---

## 13. Riscos

| Risco | Impacto | Mitigação | PoC / prova |
|---|---|---|---|
| | | | |

---

## 14. Critérios de aceite

Numerados, observáveis, um por linha. Cada RF do §5 aparece em pelo menos um.

| # | Critério | Verifica |
|---|---|---|
| 1 | DADO <estado> QUANDO <ação> ENTÃO <resultado observável> | RF-<FEAT>-01 |
| 2 | DADO <...> QUANDO <...> ENTÃO <...> | RF-<FEAT>-02 |
| 3 | DADO capacidade Indisponível QUANDO <ação> ENTÃO a UI <comportamento íntegro>, sem erro | NFR degradação |
| 4 | DADO <cenário de DPI/monitor> QUANDO <ação> ENTÃO <resultado> | NFR DPI/multi-monitor |

**Testes previstos** (planejados; nada existe na Fase 0)

| Onde | O que cobre | Roda sem Windows real? |
|---|---|---|
| `desktop/src/<modulo>/` (teste unitário ao lado) | | sim / não |
| `desktop/tests/<...>.rs` (integração) | | sim / não |
| `desktop/benches/<...>.rs` (funções puras) | | sim |
| Manual no Windows (checklist em [QUALITY](../../QUALITY.md)) | | não |

Critério que não deu para provar no ambiente: o relatório diz **"não provado"**.

---

## 15. Rollout

1. **Ordem:** <núcleo → plataforma → apresentação, ou o que for>
2. **Opção de config / feature flag:** <nome, default, e o que acontece desligada>
3. **Migração de config:** <versão do schema; nenhuma ou passo a passo>
4. **Plataformas:** <Windows agora; Linux na Fase 7>
5. **Rollback:** <desligar a opção basta? config migrada volta? o app restaura o estado do sistema em
   falha?>

---

## 16. Impacto na documentação (mesma entrega)

- [ ] [CHANGELOG](../../CHANGELOG.md): o quê **e o porquê**
- [ ] [PRD](../../PRD.md): `RF-NNN`/`RNF-NNN` afetado
- [ ] [ARCHITECTURE](../../ARCHITECTURE.md): módulo, thread ou fluxo novo
- [ ] [DESIGN](../../DESIGN.md): token, estado ou animação novo
- [ ] [PLATFORM-INTEGRATION](../../PLATFORM-INTEGRATION.md): API, limite ou PoC resolvida
- [ ] [STACK](../../STACK.md) e [DECISIONS](../../DECISIONS.md): dependência nova exige ADR
- [ ] [SECURITY](../../../SECURITY.md): se mudou superfície de ataque, dado ou permissão
- [ ] [CLAUDE.md](../../../CLAUDE.md): só se mudou regra fixa ou fechou fase

---

## 17. Decisões em aberto

| # | Questão | Default proposto | Decide |
|---|---|---|---|
| D1 | | | Mantenedor |
| D2 | | | Mantenedor |

---

## 18. Anexo: handoff para implementação

Preencha [`../TEMPLATE-handoff.md`](../TEMPLATE-handoff.md) a partir desta spec: um handoff por área de
arquivos. Liste aqui a divisão e a rastreabilidade.

| Handoff | Área de arquivos | Requisitos que fecha | Dono |
|---|---|---|---|
| H1 | `desktop/src/core/...` | RF-<FEAT>-01, RF-<FEAT>-02 | Sonnet |
| H2 | `desktop/src/platform/windows/...` | RF-<FEAT>-03 | Sonnet (revisão crítica Opus) |
| H3 | testes + doc afetada | todos | Sonnet |

A última entrega de cada handoff é sempre **testes + autorrevisão**; o Opus revisa de forma crítica o
que tocar `unsafe`, threads ou persistência.
