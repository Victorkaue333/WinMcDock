# ARCHITECTURE — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Precedência.** Este documento é a casa de módulos, camadas, dependências, threads, fluxos e diagramas.
> Requisitos (RF/RNF) vivem em [`PRD.md`](PRD.md); stack e licenças em [`STACK.md`](STACK.md); APIs de plataforma,
> matriz de compatibilidade e PoCs em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md); decisões em
> [`DECISIONS.md`](DECISIONS.md); tokens e anatomia visual em [`DESIGN.md`](DESIGN.md). Em divergência, a ADR
> aceita prevalece sobre este texto, e uma ADR nova só nasce com aval do mantenedor.

> **Tudo aqui é planejado.** Não existe código, `desktop/`, Cargo, build nem release. Estrutura, nomes de tipos,
> traits e eventos são **propostas** a validar nas PoCs e nas Fases 1+. Nada deste documento descreve funcionalidade
> implementada. WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## 1. Visão geral

WinMcDock é uma Dock flutuante nativa, escrita em Rust, para Windows (primeira plataforma de implementação e
validação) e, depois, Linux. A arquitetura tem cinco traços:

| Traço | Significado |
|---|---|
| Monólito modular | Um processo, um crate em `desktop/` (lib + bin `windock`). Sem múltiplos processos, sem crates fragmentados (ADR-002) |
| Nativo | Sem web runtime, sem backend local, sem banco (ADR-001) |
| Orientado a eventos | O sistema operacional avisa; a Dock reage. Sem polling de alta frequência (ADR-007) |
| Renderização sob demanda | Nenhum frame sem motivo: o relógio de animação só roda enquanto há animação ativa (RNF-004, RNF-017) |
| Multiplataforma desde o desenho | Camadas compartilhadas não conhecem o sistema operacional; tudo específico fica atrás de `platform/` (ADR-004, RNF-019) |

O Linux entra na Fase 7. Nesta etapa só se garante que nenhuma camada compartilhada dependa do Windows.
Windows, X11 e Wayland **não** são tratados como equivalentes (ADR-013).

## 2. Contexto do sistema

```mermaid
flowchart TD
    user["Usuário"] --> dock["WinMcDock - processo único"]
    dock --> os["Sistema operacional - janelas, shell, monitores, áudio, rede"]
    dock --> fs["Arquivos locais - config, cache de ícones, logs"]
    os --> apps["Aplicativos de terceiros"]
    os --> native["Barra nativa e Explorer - coexistência"]
    dock -.->|"nenhum tráfego de rede"| net["Internet - não usada"]
    release["GitHub Releases - só distribuição"] -.-> user
```

Sem conta, sem nuvem, sem telemetria (RNF-009, RNF-018). A única relação externa é a distribuição de binários.

## 3. Camadas e módulos

Mapeamento entre os nomes do briefing e os módulos planejados:

| Camada (briefing) | Módulo planejado | Escopo |
|---|---|---|
| Application | `application/` | Compartilhado (composição escolhe o adapter) |
| Core / Shared application core | `core/` | Compartilhado |
| Presentation / UI, Shared presentation | `presentation/` + `ui/` | Compartilhado |
| Rendering and Animation, Shared animation engine | `animation/` | Compartilhado |
| Configuration, Shared configuration | `config/` | Compartilhado |
| Icon Cache | `icons/` | Compartilhado (normalização e cache) |
| Diagnostics | `diagnostics/` | Transversal |
| Shared design system | `ui/` (`.slint`, tokens) | Compartilhado |
| Platform abstraction layer, Platform capabilities | `platform/mod.rs` | Compartilhado |
| Windows Integration / Windows adapter | `platform/windows/` | Específico, Windows |
| Linux adapter | `platform/linux/` | Específico, Linux (Fase 7) |
| Platform-specific fallbacks | `platform/*` + `Capabilities` | Por adapter |

### 3.1. Responsabilidades, permissões e dependências

| Módulo | Responsabilidade | Pode | Não pode | Depende de |
|---|---|---|---|---|
| `application/` | Ciclo de vida, single instance, composição dos módulos, escolha do adapter, shutdown seguro | `cfg(target_os)` na composição; criar threads e canais | Conter regra de domínio | todos |
| `core/` | Modelos de domínio, estado da Dock, `Command`, eventos, regras, contratos internos | Ser puro e testável sem SO | Importar `windows`, `slint` ou crates Linux; fazer I/O | nenhum módulo do projeto |
| `presentation/` | Ponte `core` ⇄ Slint: view-models, bindings, callbacks | Traduzir estado em modelo visual; emitir `Command` | Chamar API do SO; bloquear a thread de UI | `core`, `animation`, Slint |
| `ui/` | Arquivos `.slint`: componentes e tokens do design system | Declarar layout, estados e animações declarativas | Conter lógica de negócio | Slint |
| `animation/` | Magnificação, interpolação, molas e easings, relógio de animação | Ser pura: tempo entra, geometria sai | Tocar em janela, GPU ou SO | `core` |
| `config/` | Schema versionado, validação, migração, gravação atômica, backup | Ler e gravar arquivos locais | Conhecer a plataforma além de caminhos injetados | `core` |
| `icons/` | Normalização (Native, Rounded, Glass), cache em memória (LRU) e disco, invalidação | Processar bitmap bruto uma vez | Extrair ícone do SO; processar durante animação | `core` |
| `platform/` (PAL) | Traits por área, `Capabilities`, tipos de evento de plataforma | Ser o único lugar com `cfg(target_os)` além da composição | Vazar tipo de API nativa para fora | `core` |
| `platform/windows/` | Adapter Windows: janela, apps, ícones, monitores, DPI, eventos, áudio, rede, shell, composição, inicialização, barra nativa, energia | `unsafe` e FFI, com contrato e `// SAFETY:` | Conter regra de domínio | `core`, `windows` |
| `platform/linux/` | Adapter Linux (Fase 7): `x11/`, `wayland/`, `dbus/`, `freedesktop/` | Idem, no seu alvo | Presumir equivalência com Windows | `core`, crates Linux a avaliar |
| `diagnostics/` | `tracing`, panic hook, log rotativo local, métricas locais | Ser usado por todos | Enviar dado para fora; registrar dado pessoal desnecessário | `tracing` |

### 3.2. Dependências entre módulos

```mermaid
flowchart TD
    application --> core
    application --> presentation
    application --> platform
    application --> config
    application --> icons
    application --> diagnostics
    presentation --> core
    presentation --> animation
    presentation --> ui
    animation --> core
    config --> core
    icons --> core
    platform --> core
    winadapter["platform windows"] --> platform
    linadapter["platform linux - Fase 7"] --> platform
```

Regras (verificáveis por revisão e, quando houver CI, por checagem de imports):

1. `core` não depende de nenhum módulo do projeto nem de crates de SO ou UI.
2. `animation`, `config` e `icons` dependem só de `core`.
3. `platform` depende de `core` (tipos) e define as traits; os adapters as implementam.
4. `presentation` depende de `core`, `animation` e Slint, nunca de `platform`.
5. `application` é o único que enxerga todos e escolhe o adapter.
6. `diagnostics` é transversal e não importa módulos de domínio.
7. Sem dependência circular. Dependência nova entre módulos exige justificativa em revisão.

### 3.3. Componentes principais

```mermaid
flowchart LR
    subgraph shared["Camadas compartilhadas"]
        core["core"]
        pres["presentation"]
        anim["animation"]
        cfg["config"]
        ico["icons"]
        ui["ui - design system"]
    end
    app["application"] --> shared
    app --> pal["platform - PAL e Capabilities"]
    pal --> win["Windows adapter"]
    pal --> lin["Linux adapter - Fase 7"]
    diag["diagnostics"] -.-> app
    win --> winos["Win32, Shell, DWM, Core Audio"]
    lin --> linos["X11, Wayland, D-Bus, Freedesktop"]
```

## 4. Estrutura planejada de `desktop/`

> **Proposta. O diretório `desktop/` NÃO existe e NÃO é criado na Fase 0.** Só a Fase 1, com autorização explícita
> do mantenedor, o cria.

```text
desktop/
├── Cargo.toml / Cargo.lock      # pacote winmcdock, bin windock
├── build.rs                     # compila ui/*.slint (slint-build) - se ADR-003 aprovado
├── src/
│   ├── main.rs                  # fino: chama application::run
│   ├── lib.rs                   # expõe módulos para tests/ e benches/
│   ├── application/             # ciclo de vida, composição, single instance, shutdown
│   ├── core/                    # domínio puro: estado da Dock, comandos, eventos, regras
│   ├── presentation/            # ponte core e Slint: view-models, bindings, callbacks
│   ├── animation/               # magnificação, interpolação, molas/easings, relógio de animação
│   ├── platform/
│   │   ├── mod.rs               # PAL: traits por área + Capabilities; único lugar com cfg(target_os)
│   │   ├── windows/             # adapter Windows (FFI/unsafe): window, apps, icons, monitors, dpi, events,
│   │   │                        # audio, network, shell, composition, startup, taskbar, power
│   │   └── linux/               # adapter Linux (Fase 7): x11/, wayland/, dbus/, freedesktop/
│   ├── config/                  # schema versionado, validação, migração, gravação atômica
│   ├── icons/                   # normalização (Native/Rounded/Glass) + cache memória (LRU) e disco
│   └── diagnostics/             # tracing, panic hook, arquivo de log, métricas locais
├── ui/                          # arquivos .slint (componentes, tokens)
├── assets/                      # ícones próprios (fallback), sem ativos da Apple
├── tests/                       # integração (parte só roda em Windows)
└── benches/                     # benchmarks de funções puras (layout, magnificação)
```

### 4.1. Avaliação da proposta do mantenedor

A estrutura conceitual do briefing (`application`, `core`, `platform/windows`, `presentation`, `animation`, `config`,
`diagnostics`, `ui`, `assets`, `tests`, `benches`) foi **aceita como base** e ajustada:

| Ajuste | Motivo |
|---|---|
| `+ icons/` | Cumpre o módulo Icon Cache e abriga a normalização (ADR-015). Sem ele, a normalização iria para `presentation` ou `platform`, misturando responsabilidades |
| `+ platform/linux/` e `platform/mod.rs` | Atualização de escopo: Linux planejado e PAL explícita (ADR-004, ADR-013) |
| `+ build.rs` | Compilar `ui/*.slint`; só existe se o ADR-003 for aprovado |
| `main.rs` fino + `lib.rs` | Permite `tests/` e `benches/` importarem os módulos; o binário só chama `application::run` |
| Pacote único, sem workspace | Evita fragmentação prematura (ADR-002). Dividir em crates só com medição que justifique (tempo de build, fronteira forçada) |
| `ui/` separado de `presentation/` | `ui/` é declarativo (`.slint`); `presentation/` é Rust que liga o estado ao Slint |

Pontos que continuam abertos e dependem de PoC ou ADR: o framework de UI (ADR-003, `[PRECISA ESCLARECER: qual
licença do Slint usar e como cumprir a atribuição]`), o renderizador (ADR-010) e o modelo final de threads (ADR-012).

### 4.2. Organização por funcionalidade (17/dez/2026)

Decisão do mantenedor para que agentes em paralelo não editem o mesmo arquivo: cada funcionalidade tem seus
arquivos, e as regras de negócio sem dependência de SO ficam em `core`. Só estrutura, sem mudança de comportamento.

Regra de pastas: todo módulo filho de uma camada ou de um módulo contêiner (`application/`, `application/shell/`,
`core/`, `animation/`, `config/`, `config/schema/`, `diagnostics/`, `icons/`, `platform/windows/`, `presentation/`,
`presentation/control_center/pages/`) é uma pasta com `mod.rs` como entrada (`core/dock/mod.rs`, nunca `core/dock.rs`).
Arquivo novo de uma funcionalidade entra na pasta dela, declarado com `mod` no `mod.rs` dela. Partes de uma pasta já
existente ficam como arquivos dentro dela (`dock_painter/{scene,scrim,shapes,text,tests}.rs`,
`control_center/{mapping,update_view,render_test,ui_test}.rs`). Páginas Slint: `ui/pages/<página>/<página>.slint`;
`ui/app.slint`, `settings.slint`, `tokens.slint`, `components.slint` e `ui/pages/common.slint` são compartilhados.

| Onde | Como fica |
|---|---|
| `application/shell/` | `mod.rs` com o `App` (campos, construção, despachantes, `with_app`); uma pasta por funcionalidade com `impl App`: `dock`, `motion`, `drag`, `menu`, `icons`, `system`, `monitors`, `primary_bar`, `preview`, `island`, `control_center`, `cc_pages`, `updater`, `config_apply` |
| `presentation/control_center/pages/` | uma pasta por página: a parte do `UiState` da página (config ↔ `Settings`) e os callbacks dela; `live/` atende Monitores e Desempenho. `mapping.rs` só monta o `UiState`; `control_center/mod.rs` cuida da janela |
| `config/schema/` | uma pasta por seção (`appearance/`, `layout/`, `windows/`…), reexportados em `schema/mod.rs`; o formato JSON é o mesmo (teste de ida e volta byte a byte com uma config completa) |
| `core/` | `drag` (índice de inserção e alvo do arraste), `pins` (mover, adicionar, remover fixados), `notice` (avisos novos da ilha) |
| `ui/settings.slint` | continua um arquivo: um `global` do Slint não se divide entre arquivos e várias propriedades servem a mais de uma página |

Arquivos compartilhados ficam poucos e só recebem acréscimos (lista de `mod`, campos do `App`, campos do `UiState` e
do `Config`).

## 5. Princípios arquiteturais

| Princípio | Aplicação neste projeto |
|---|---|
| Separation of Concerns | Um módulo, uma razão de mudar; tabela da seção 3.1 |
| Single Responsibility | Trait pequena por área da plataforma; função que faz uma coisa |
| Dependency Inversion (quando apropriada) | `core` e `application` dependem das traits do PAL, não do adapter. Só onde há segunda implementação planejada |
| Encapsulamento de APIs nativas | Tipo nativo (`HWND`, `HICON`, `IShellItem`) nunca cruza a fronteira de `platform/` |
| Composição de módulos | `application` monta; módulos não se instanciam entre si |
| Explicit ownership | Cada recurso tem um dono; compartilhamento só via `Arc`/canal, com motivo |
| RAII | Todo handle nativo é embrulhado em tipo que libera no `Drop` |
| Segurança de memória | Rust seguro por padrão; `unsafe` isolado e justificado (seção 5.1) |
| Gerenciamento de handles | Sem handle solto; contagem de handles faz parte do teste de 72 h (RNF-007) |
| Testabilidade | `core`, `config`, `animation` testáveis sem FFI (RNF-013); PAL com implementação falsa em testes |
| Tratamento explícito de erros | Seção 11 |
| Imutabilidade quando aplicável | Estado publicado para a UI é cópia/snapshot imutável; mutação só no redutor do `core` |
| Renderização sob demanda | Seção 9; ADR-007 |
| Event-driven | Seção 8; ADR-007 |
| Evitar polling | Proibido polling de alta frequência; polling lento só com PoC e ADR que o justifique |
| Evitar overengineering | Trait só quando a segunda implementação está planejada, com o mínimo de métodos; sem crate "multiplataforma" que esconda diferenças reais |

### 5.1. Política de `unsafe` e FFI

| Regra | Detalhe |
|---|---|
| Onde | `unsafe` e FFI **só** em `platform/windows/` (e `platform/linux/` na Fase 7). Fora de `platform/`: proibido (RNF-012) |
| Justificativa | Todo bloco `unsafe` leva comentário `// SAFETY:` com a invariante que o torna válido |
| Escopo | Bloco mínimo: o `unsafe` envolve a chamada, não a função inteira |
| Wrappers seguros | `HANDLE`, `HWND`, `HICON`, `HBITMAP` e objetos COM entram em tipos RAII com `Drop`; a API pública do adapter é segura |
| Erros em FFI | Sem `unwrap`/`expect` em caminho de FFI; todo retorno de API é checado e convertido em erro tipado |
| Contrato | Cada função do adapter documenta thread esperada, ciclo de vida do recurso e o que acontece em falha |
| Revisão | Mudança em `platform/windows/` ou qualquer `unsafe` passa por revisão crítica antes de entrar |

### 5.2. Compilação condicional

- `cfg(target_os = "windows")` e `cfg(target_os = "linux")` aparecem **somente** em `platform/` e na composição em
  `application/` (RNF-019). Nenhum outro módulo usa `cfg(target_os)`.
- Dependências por alvo no Cargo: `[target.'cfg(windows)'.dependencies]` para `windows`; as crates Linux, depois de
  avaliadas, em `[target.'cfg(target_os = "linux")'.dependencies]`.
- **Despacho estático:** o adapter é escolhido em tempo de compilação e usado por genéricos ou por um alias de tipo.
  `dyn Trait` só onde a heterogeneidade for real e medida.
- Desde a Fase 1, a CI (quando existir; ADR-014) compila e testa as camadas compartilhadas também em Linux, para
  impedir vazamento de dependência do Windows.

### 5.3. Contra a abstração especulativa

A PAL nasce com o **mínimo** de métodos que o Windows exige agora. Uma trait só ganha método quando um recurso real
o pede; um segundo adapter só ajusta a trait quando a Fase 7 provar a diferença. Não se cria camada de "utilitário
genérico do SO", nem biblioteca de portabilidade própria. Se a Fase 7 mostrar que a PAL escolhida erra, a correção
é uma ADR, não um remendo.

## 6. Abstração de plataforma e capacidades

A PAL (`platform/mod.rs`) agrupa traits por área; cada adapter implementa as que sua plataforma suporta.

| Área | Responsabilidade (nível de conceito) |
|---|---|
| Superfície da Dock | Criar/posicionar a janela da Dock, topmost, transparência, click-through, backdrop |
| Janelas | Listar, observar e ativar janelas de terceiros |
| Apps e lançamento | Descobrir aplicativos, identidade de app, abrir |
| Ícones | Extrair o maior bitmap disponível de um app (sem normalizar) |
| Monitores | Enumerar monitores, áreas úteis, DPI e escala |
| Controles do sistema | Volume, rede, bateria, idioma, relógio, quando existirem |
| Eventos | Entregar `PlatformEvent` ao core |

Assinaturas, APIs e matriz de compatibilidade ficam em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md).

### 6.1. `Capabilities`

Cada recurso é declarado pelo adapter como **Suportado**, **Degradado** (com o motivo) ou **Indisponível**.
A UI só oferece o que a plataforma suporta e degrada sem quebrar (RF-022).

| Exemplo (proposta) | Windows 11 22H2+ | Linux (a avaliar na Fase 7) |
|---|---|---|
| Backdrop blur real | A validar (PoC-04); se não provar, Degradado (translucidez sem blur) | Depende do compositor |
| Lista de janelas de terceiros | A validar (PoC-06) | Depende de X11/Wayland e compositor |
| Badges de apps | A validar (PoC-11) | A validar (PoC-18) |

A tabela acima é ilustrativa; a matriz oficial está em `PLATFORM-INTEGRATION.md`.

```mermaid
flowchart TD
    core["core e presentation - sem API de SO"] --> pal["PAL - traits por área"]
    pal --> caps["Capabilities - Suportado, Degradado, Indisponível"]
    pal --> win["Windows adapter - windows-rs"]
    pal --> lin["Linux adapter - X11, Wayland, D-Bus"]
    caps --> ui["UI oferece só o que o adapter declarou"]
    win --> winfb["Fallback Windows - ex.: translucidez sem blur"]
    lin --> linfb["Fallback Linux - por compositor, definido na Fase 7"]
```

## 7. Modelo de threads (ADR-012, Proposta)

| Thread | Dono de | Regra |
|---|---|---|
| UI | Loop do Slint/winit e **todos** os objetos Slint | Nunca bloqueia; recebe trabalho pronto por `slint::invoke_from_event_loop` |
| Plataforma | Loop de mensagens Win32 próprio (`GetMessageW`) e janela oculta para hooks | Recebe `SetWinEventHook` out-of-context, `RegisterShellHookWindow`, `WM_DISPLAYCHANGE`, `WM_SETTINGCHANGE`, `WM_POWERBROADCAST` e `TaskbarCreated`; converte em `PlatformEvent` |
| Workers | Trabalho bloqueante: extração de ícone, `ShellExecuteExW`, leitura/escrita de arquivo | Cada worker inicializa o próprio COM; resultado volta por canal |

Regras:

- **Afinidade de thread.** Janela, hooks e loop de mensagens pertencem à thread que os criou. Objetos Slint
  pertencem à thread de UI. Nada atravessa thread sem canal.
- **COM por thread.** `CoInitializeEx` em cada thread que usa COM; STA onde a Shell exige. `CoUninitialize` no
  encerramento da thread. Objeto COM não é compartilhado entre threads sem marshaling.
- **Comunicação.** Canais entre threads; para a UI, só `invoke_from_event_loop`. Sem estado mutável compartilhado
  como caminho principal.
- **Ciclo de vida de recursos gráficos.** Bitmaps, texturas e contexto do renderizador são criados e destruídos na
  thread de UI; recursos nativos (`HICON`, `HBITMAP`) são convertidos em bitmap próprio e liberados na thread que
  os obteve, antes de cruzar para o `core`.
- **Encerramento.** `application` sinaliza parada, aguarda workers com prazo, libera hooks e restaura a barra
  nativa se ela foi ocultada (seção 11).
- **Linux:** o modelo equivalente (X11, Wayland, D-Bus) será definido na Fase 7, com a ADR-013. Nenhuma
  equivalência é presumida.

O modelo é proposta: PoC-01 e PoC-06 confirmam o acesso ao HWND e a convivência do loop Slint com o loop próprio.

## 8. Contratos internos e fluxo de eventos

Todos os nomes abaixo são **propostas**.

### 8.1. Contratos

| Contrato | Direção | Descrição |
|---|---|---|
| `Command` | UI para core | Intenção do usuário. Propostas: `LaunchApp`, `FocusWindow`, `Pin`, `Unpin`, `Reorder`. O core valida e decide o efeito |
| `PlatformEvent` | platform para core | Fato observado no SO. Propostas: `WindowCreated`, `WindowDestroyed`, `ForegroundChanged`, `MonitorsChanged`, `DpiChanged`, `SettingsChanged`, `ExplorerRestarted`, `PowerResumed` |
| `DockState` | core | Estado único e imutável por versão: itens fixados e em execução, ordem, foco, monitor, indicadores. O redutor produz o próximo estado |
| `Capabilities` | platform para core/UI | Seção 6.1 |
| Efeito | core para platform | Pedido de ação no SO (abrir app, ativar janela), executado em worker |

### 8.2. Fluxo de eventos

```mermaid
flowchart LR
    os["SO"] --> plat["platform - thread de plataforma"]
    plat -->|"PlatformEvent"| core["core - redutor"]
    ui["UI - cliques e hover"] -->|"Command"| core
    core -->|"novo DockState"| pres["presentation - atualiza modelo"]
    pres --> slint["Slint - redesenha só se mudou"]
    core -->|"efeito"| worker["worker - chamada ao SO"]
    worker -->|"resultado como evento"| core
```

Resumo: evento de plataforma, o `core` reduz o estado, a apresentação atualiza o modelo, o Slint redesenha só se algo
mudou. UI emite `Command`, o `core` valida, o efeito vai à plataforma por worker e o resultado volta como evento.

### 8.3. Ciclo de vida da aplicação

```mermaid
flowchart TD
    start["Início do processo"] --> single["Single instance - mutex nomeado"]
    single -->|"já existe"| exit0["Encerra e sinaliza a instância ativa"]
    single -->|"primeira"| diag["Inicia diagnostics"]
    diag --> cfg["Carrega config - valida, migra, recupera"]
    cfg --> plat["Inicia thread de plataforma e Capabilities"]
    plat --> ui["Cria janela e carrega estado inicial"]
    ui --> run["Loop de eventos - em repouso, sem frames"]
    run --> stop["Pedido de saída ou fim de sessão"]
    stop --> restore["Restaura barra nativa se oculta"]
    restore --> save["Grava config pendente"]
    save --> free["Libera hooks, workers, handles"]
    free --> fim["Fim"]
```

## 9. Renderização e animação

- A UI só renderiza quando algo muda (estado novo, hover, animação ativa). Em repouso: zero frames, zero timers de
  alta frequência (RNF-004, RNF-017).
- A animação é **por tempo, não por frame**: a posição vem de `t` decorrido, então 60, 120 e 144 Hz dão o mesmo
  movimento (RNF-003). O módulo `animation/` é puro: recebe tempo e entrada, devolve geometria.
- O relógio de animação liga quando uma animação começa e desliga quando a última termina.
- A magnificação reduz bitmaps já prontos; nunca amplia além do bitmap original e nunca reprocessa ícone durante a
  animação (ADR-015).
- Renderizador (FemtoVG, Skia, software) é opção do Slint e fica para a PoC-02 e a ADR-010.

```mermaid
flowchart TD
    idle["Repouso - sem frames, sem timers"] -->|"hover, estado novo, abrir app"| start["Inicia animação - registra t0"]
    start --> clock["Relógio de animação ligado"]
    clock --> frame["Frame: geometria em função do tempo decorrido"]
    frame --> draw["Slint desenha só o que mudou"]
    draw --> done{"Alguma animação ativa?"}
    done -->|"sim"| clock
    done -->|"não"| stop["Desliga o relógio"]
    stop --> idle
```

## 10. Fluxos principais

### 10.1. Abertura de aplicativo

```mermaid
sequenceDiagram
    participant U as Usuário
    participant UI as UI
    participant C as core
    participant W as worker
    participant P as platform
    U->>UI: clica no ícone
    UI->>C: Command LaunchApp
    C->>C: valida e marca Launching
    C-->>UI: novo estado, ícone em Launching
    C->>W: efeito de abrir
    W->>P: abrir app, fora da thread de UI
    P-->>W: sucesso ou erro tipado
    W-->>C: evento de resultado
    C-->>UI: Running ou Attention com erro
```

Se o app já tem janela, o `Command` vira `FocusWindow` (PoC-07 trata as regras de foreground). Toda falha vira estado
visível, nunca silêncio.

### 10.2. Detecção de janelas

```mermaid
flowchart TD
    hooks["Thread de plataforma: hooks e shell hook"] --> raw["Evento bruto - janela criada, destruída, foco"]
    raw --> filter["Filtra: só janelas de aplicativo - não ferramenta, não oculta"]
    filter --> ident["Resolve identidade de app - PoC-06"]
    ident --> ev["PlatformEvent: WindowCreated, WindowDestroyed, ForegroundChanged"]
    ev --> core["core agrupa janelas por app e atualiza indicadores"]
    core --> ui["UI mostra indicador de execução"]
    hooks -.->|"na partida e após ExplorerRestarted"| scan["Varredura inicial única para reconciliar"]
    scan --> filter
```

A varredura (enumeração) só acontece na partida e na reconciliação; o dia a dia é por eventos.

### 10.3. Pipeline de ícones (ADR-015, Proposta)

1. A plataforma extrai o **maior bitmap disponível** do app (worker). A normalização **não** é feita na plataforma.
2. `icons/` normaliza **uma vez** por (app, estilo, tamanho em pixel físico, tema). O tamanho físico é
   `icon.size × icon.scale.max × escala do monitor`.
3. O resultado vai para o cache em memória (LRU) e em disco; o disco evita reprocessar após reiniciar.
4. A UI só desenha bitmaps prontos. Magnificação reduz, nunca amplia além do bitmap.
5. Invalidação: mudança do executável/ícone, troca de estilo ou de tema, mudança de DPI, limite do LRU.

Normalização: detecta a área útil (margem transparente), preserva a proporção, aplica padding adaptativo, usa fundo
squircle só em Rounded e Glass e nunca corta nem distorce o logotipo. Estilos e aparência: [`DESIGN.md`](DESIGN.md).

```mermaid
flowchart TD
    req["Pedido de ícone: app, estilo, tamanho físico, tema"] --> mem{"Cache em memória?"}
    mem -->|"sim"| draw["UI desenha bitmap pronto"]
    mem -->|"não"| disk{"Cache em disco?"}
    disk -->|"sim"| load["Carrega e coloca na memória"]
    disk -->|"não"| extract["Worker: plataforma extrai o maior bitmap"]
    extract -->|"falha"| fb["Ícone de fallback próprio, erro registrado"]
    extract --> norm["icons normaliza uma vez"]
    norm --> store["Grava em disco e memória"]
    load --> draw
    store --> draw
    fb --> draw
```

### 10.4. Persistência de configurações

| Item | Decisão (ADR-005, Aceita) |
|---|---|
| Formato | JSON (`serde_json`), com campo `schema_version`. Sem banco |
| Local, Windows | `%APPDATA%\WinMcDock\config.json` e `config.json.bak`; cache de ícones em `%LOCALAPPDATA%\WinMcDock\cache\icons\`; logs em `%LOCALAPPDATA%\WinMcDock\logs\` |
| Local, Linux (XDG) | `$XDG_CONFIG_HOME/winmcdock/config.json`, `$XDG_CACHE_HOME/winmcdock/icons/`, `$XDG_STATE_HOME/winmcdock/logs/` |
| Gravação atômica | Arquivo temporário no mesmo diretório, flush, rename/replace. Nunca grava direto no arquivo final |
| Backup | Antes de substituir, o arquivo válido anterior vira `config.json.bak` |
| Migração | Versão antiga é migrada em memória por funções encadeadas e regravada atomicamente; versão futura desconhecida não é sobrescrita |
| Recuperação | Arquivo ilegível ou inválido: tenta o `.bak`; se falhar, usa padrões e preserva o arquivo ruim com outro nome para diagnóstico (RNF-016) |
| Validação | Todo campo é validado e limitado (faixas dos tokens); valor inválido volta ao padrão com aviso no log |
| Frequência | Gravação com debounce, nunca a cada evento de UI |

Campos e escopo da persistência: RF-017 em [`PRD.md`](PRD.md).

```mermaid
flowchart TD
    boot["Partida"] --> read["Lê config.json"]
    read -->|"ok"| ver{"schema_version"}
    read -->|"ilegível ou inválido"| bak["Tenta config.json.bak"]
    bak -->|"ok"| ver
    bak -->|"falha"| def["Padrões; arquivo ruim preservado com outro nome"]
    ver -->|"antiga"| mig["Migra em memória"]
    ver -->|"atual"| use["Usa"]
    ver -->|"futura desconhecida"| ro["Usa padrões e não sobrescreve"]
    mig --> use
    def --> use
    chg["Mudança de configuração"] --> deb["Debounce"]
    deb --> tmp["Grava arquivo temporário no mesmo diretório"]
    tmp --> flush["Flush"]
    flush --> keep["Mantém o anterior como .bak"]
    keep --> rep["Rename ou replace atômico"]
```

### 10.5. Integração com o Windows

```mermaid
flowchart TD
    subgraph dock["WinMcDock"]
        core["core"] --> pal["PAL"]
        pal --> win["platform windows - FFI isolado"]
    end
    win --> win32["Win32 - janelas, hooks, mensagens"]
    win --> shell["Shell - apps, ícones, abertura"]
    win --> dwm["DWM - backdrop"]
    win --> audio["Core Audio - volume"]
    win --> net["Rede - estado de conectividade"]
    win --> reg["Registro HKCU - inicialização"]
    win32 --> ev["Eventos: janelas, monitores, DPI, energia, TaskbarCreated"]
    ev --> pal
```

O catálogo de APIs, limites, o que não tem API pública e as PoCs estão em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md).
Este documento não repete essas tabelas.

## 11. Tratamento de erros e diagnóstico

| Regra | Detalhe |
|---|---|
| Erro tipado por módulo | Cada módulo define seu enum de erro (`thiserror` é candidata; avaliar em `STACK.md`); sem `String` solta como erro |
| Fronteira | O adapter converte erro nativo em erro tipado da PAL; o `core` decide a política (retry, estado `Attention`, ignorar) |
| Sem `panic` em caminho normal | `unwrap`/`expect`/indexação que pode falhar proibidos em caminho de produção; permitidos em testes. Em FFI, proibidos sempre |
| Falha de recurso | Ícone não extraído: fallback próprio. App não abre: estado visível e log. Janela some: reconciliação |
| Panic hook | Instalado em `diagnostics/`. Registra o panic no log local e, **se a barra nativa estiver oculta pelo WinMcDock, a restaura** antes de sair (ADR-009, RNF-016) |
| Diagnóstico | `tracing` estruturado, nível configurável, log local rotativo, sem envio remoto (ADR-006, RNF-014). Métricas locais (contagem de handles, memória, frames) para a metodologia de [`QUALITY.md`](QUALITY.md) |
| Privacidade | Log sem dado pessoal desnecessário: caminhos de usuário e títulos de janela só em nível de depuração e nunca persistidos por padrão |

Restauração da barra nativa em falha é o requisito mais sensível do módulo de plataforma: o processo só oculta a
barra de forma reversível (RF-016, PoC-12) e registra o estado para recuperar na próxima partida caso o processo
morra sem o panic hook (`[PRECISA ESCLARECER: mecanismo de recuperação quando o processo é encerrado à força com a barra oculta]`).

## 12. Outras decisões estruturais

- **Single instance.** Windows: mutex nomeado `Local\…`. Linux: lock em `$XDG_RUNTIME_DIR`. Segunda instância
  encerra e sinaliza a primeira.
- **Inicialização automática (opt-in, removível).** Windows: valor em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  (sem admin). Linux: `$XDG_CONFIG_HOME/autostart/winmcdock.desktop` (XDG Autostart).
- **Coexistência com a barra nativa (ADR-009).** A Dock convive com a barra do Explorer; ocultá-la é opcional,
  reversível e restaurada em saída, falha e `TaskbarCreated` (reinício do Explorer).
- **Material de vidro (ADR-008, Proposta).** Backdrop documentado do DWM com fallback; API não documentada nunca é
  caminho principal.
- **CI/CD (ADR-014, planejada, não implementada).** GitHub Actions com jobs por plataforma, fmt, clippy, test,
  build release, empacotamento e `SHA256SUMS`; release por tag `vX.Y.Z` com rascunho revisado pelo mantenedor.
  Comandos como `cargo build --release --locked` são **planejados (Fase 1+)**.

## 13. Riscos arquiteturais

| # | Risco | Mitigação planejada |
|---|---|---|
| 1 | Slint não dar controle suficiente de HWND, transparência, click-through ou backdrop (PoC-01, 03, 04) | Plano B: janela Win32 própria + Direct2D/DirectComposition, com ADR novo; a PAL isola a superfície da Dock para limitar o custo da troca |
| 2 | Licença do Slint (atribuição obrigatória ou comercial; GPLv3 conflita com a intenção MIT) | ADR-003; `[PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição]` |
| 3 | Meta de memória (20 a 50 MB) incompatível com renderizador GPU | PoC-02 mede; ADR-010 escolhe |
| 4 | Foreground restrito do Windows impede foco confiável | PoC-07 |
| 5 | Blur real não combinar com janela transparente do Slint | PoC-04; fallback de translucidez |
| 6 | Barra nativa oculta e app cair | Restauração em saída, panic hook e `TaskbarCreated`; PoC-12 |
| 7 | Comportamento não contratual do Explorer muda numa atualização | Preferir API documentada; isolar o não documentado atrás de `Capabilities` |
| 8 | DPI misto e coordenadas negativas | Geometria em unidades lógicas; testes de função pura (RNF-015) |
| 9 | Vazamento de dependência do Windows nas camadas compartilhadas | Regras de dependência (3.2), `cfg` só em `platform/` e CI compilando em Linux desde a Fase 1 |
| 10 | PAL errar o formato quando o Linux chegar | Trait mínima, sem abstração especulativa; revisão na Fase 7 por ADR |

Riscos de produto e a lista completa de PoCs: [`PRD.md`](PRD.md) e [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md).

## 14. Decisões-chave

Detalhe (contexto, alternativas, consequências) em [`DECISIONS.md`](DECISIONS.md). Status em 16/dez/2026.

| ADR | Decisão (uma linha) | Status |
|---|---|---|
| ADR-001 | Aplicação nativa multiplataforma em Rust, Windows primeiro, Linux planejado, sem web runtime | Aceita |
| ADR-002 | Monólito modular: um processo, um crate em `desktop/` | Aceita |
| ADR-003 | Slint como framework de UI e licença do Slint | Proposta (PoC-01 a 04) |
| ADR-004 | PAL em `platform/` com capacidades; adapter Windows via windows-rs; `cfg` e `unsafe` só ali | Aceita |
| ADR-005 | Persistência em JSON versionado, gravação atômica e backup, sem banco | Aceita |
| ADR-006 | Observabilidade local com `tracing`, sem telemetria | Aceita |
| ADR-007 | Orientada a eventos e renderização sob demanda, sem polling de alta frequência | Aceita |
| ADR-008 | Vidro: backdrop documentado do DWM com fallback | Proposta (PoC-04) |
| ADR-009 | Coexistência com a barra nativa; ocultação opcional, reversível e restaurada em falha | Aceita |
| ADR-010 | Renderizador do Slint (FemtoVG, Skia/D3D ou software) | Pendente (PoC-02) |
| ADR-011 | Distribuição por GitHub Releases: EXE e ZIP (Windows); AppImage, DEB, RPM (Linux); SHA-256 | Aceita (formatos); ferramenta do instalador e assinatura pendentes |
| ADR-012 | Threads: UI, plataforma com loop Win32 próprio, workers | Proposta (PoC-01, PoC-06) |
| ADR-013 | Adapter Linux: X11 e Wayland como alvos distintos; estratégia por compositor | Proposta (Fase 7) |
| ADR-014 | CI/CD com GitHub Actions: matriz Windows e Linux, gates, empacotamento, checksums | Proposta |
| ADR-015 | Pipeline de ícones: extração na plataforma, normalização compartilhada, cache | Proposta (PoC-05) |

## 15. Evolução

| Fase | Impacto arquitetural (todas dependem de autorização explícita do mantenedor) |
|---|---|
| 1 Desktop Foundation | Cria `desktop/`; esqueleto dos módulos; PAL mínima com adapter Windows; janela, DPI, ciclo de vida; PoC-01, 02, 03; CI compilando as camadas compartilhadas em Windows e Linux |
| 2 Visual Foundation | `ui/`, tokens, vidro (PoC-04), `icons/`, `animation/` e magnificação |
| 3 Application Integration | Descoberta de apps, janelas e identidade (PoC-06, 07), indicadores, persistência completa |
| 4 System Integration | Relógio, calendário, controles do sistema (PoC-09, 10) |
| 5 Desktop Experience | Múltiplos monitores, auto-hide, ocultação reversível da barra (PoC-12), drag and drop |
| 6 Quality and Distribution | Testes, benchmarks, pipeline de release, instalador e ZIP (ADR-011, ADR-014) |
| 7 Linux Integration | `platform/linux/`, ADR-013, PoC-15 a 18, capacidades e fallbacks por ambiente |

Marco `0.1.0` (proposta, aguarda aval): somente Windows x64; escopo em [`PRD.md`](PRD.md).
