# QUALITY.md — WinMcDock

Estratégia de qualidade e testes, quality gates planejados, metodologia de benchmark e checklist de revisão.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Status:** planejamento. Não existe código, `desktop/` nem Cargo; nenhum teste, gate ou benchmark foi executado
> e nenhum resultado existe. Metas de desempenho vivem em [`PRD.md`](PRD.md) (RNF) e são **metas**, não medições.
> WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

---

## 1. Princípios

1. **Medir antes de afirmar.** Nada entra em doc como resultado sem medição registrada (seção 7.5).
2. **Compilar em outro SO não prova Windows.** Um build ou teste verde em Linux não comprova compatibilidade
   com o Windows; o que toca API do sistema só vale em Windows real.
3. **Camada pura primeiro.** `core`, `config`, `animation` e a normalização de `icons` são testáveis sem
   sistema operacional e sem FFI (RNF-013 para `core`, `config` e `animation`; RNF-019 para `icons`); é onde a maior parte dos testes mora.
4. **Falha não deixa rastro.** Recuperação após erro (config corrompida, crash, reinício do Explorer) tem teste
   próprio (RNF-016).
5. **Qualidade barata e cedo.** Gates rápidos em todo commit; o que é caro (estabilidade de 72 h, benchmark)
   roda sob demanda ou em agenda.

## 2. Estratégia de testes

| Nível | O que cobre | Onde roda | Fase |
|---|---|---|---|
| Unitário | `core` (estado, comandos, regras), `config` (schema, validação, migração), `animation` (curva, interpolação), `icons` (normalização, chave de cache), cálculo de layout/largura | qualquer SO | 1+ |
| Integração | composição dos módulos, adapter da plataforma, persistência atômica em disco, canais entre threads | Windows para o adapter; qualquer SO para o resto | 1+ |
| Smoke | processo sobe, janela aparece, encerra limpo, barra nativa preservada | Windows real | 1+ |
| Manual no Windows | roteiro por versão: abrir, focar, restaurar, fixar, reordenar, menu de contexto | Windows 11 real | 3+ |
| Regressão visual | captura da Dock em temas, DPIs e estados comparada com baseline aprovada | Windows real | 2+ |
| DPI | 100, 125, 150, 175, 200, 300%; mudança de escala em execução | Windows real | 1+ |
| Múltiplos monitores | escalas mistas, coordenadas negativas, monitor principal diferente | Windows real | 5 |
| Conectar/desconectar monitor | Dock migra/reposiciona sem travar nem sumir | Windows real | 5 |
| Suspensão e retomada | estado correto, sem handle vazado, sem janela fora da tela | Windows real | 1+ |
| Memória | Private Bytes/Working Set em repouso e após uso (RNF-001) | Windows real | 6 |
| CPU e GPU | repouso e animando (RNF-002, RNF-004) | Windows real | 6 |
| Estabilidade prolongada | 72 h sem crash e sem crescimento de memória/handles/GDI acima do limite (RNF-007) | Windows real | 6 |
| Recuperação após falha | config corrompida, crash e `TaskbarCreated` (RNF-016) | Windows real | 1+ |
| Linux | X11 e Wayland (KDE Plasma, GNOME) por ambiente, sem presumir equivalência | Linux real | 7 |

### 2.1 O que é testável sem o sistema operacional

| Módulo | Por quê |
|---|---|
| `core` | domínio puro, sem dependência de plataforma nem de UI |
| `config` | serialização/validação/migração sobre arquivos temporários |
| `animation` | funções puras de tempo e posição; benchmarks de layout/magnificação |
| `icons` (normalização) | recebe bitmap bruto e devolve bitmap; extração é da plataforma |

CI futura compila e testa essas camadas em Windows **e** Linux para impedir vazamento de dependência do Windows
(ADR-014, RNF-019). Isso valida portabilidade do código compartilhado, **não** a integração com o Windows.

### 2.2 O que exige Windows real

Janela sem borda/transparente/topmost, foco e foreground, enumeração e eventos de janelas, ícones do Shell,
DPI e monitores, backdrop do DWM, áudio, rede, bateria, barra nativa, reinício do Explorer. Essas verificações
não têm substituto em outro SO nem em mock: mock prova a lógica ao redor, não a API.

### 2.3 Concorrência, corrida e threads

Toda mudança que toque threads, canais ou estado compartilhado responde: a mesma ação 2x ao mesmo tempo é
segura? Algum bloqueio na thread de UI? O estado vive só em um dono? Teste que mocka a plataforma não prova
corrida; o que não puder ser provado é registrado como "não provado".

## 3. Quality gates (planejados)

Para quando existir código-fonte (Fase 1+):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Na CI e no build de release, `cargo test` e `cargo build` rodam com `--locked` (RNF-020).

- **Planejados — não executar antes da Fase 1.** Hoje não há projeto Rust.
- Candidatos adicionais, **a avaliar** (não adotados): `cargo-deny` (licenças, fontes e avisos) e `cargo-audit`
  (vulnerabilidades do `Cargo.lock`).
- Em CI (ADR-014): matriz Windows + Linux; no Linux só as camadas compartilhadas; testes de plataforma só no
  runner do SO correspondente.
- Release usa `Cargo.lock` e toolchain fixados e `--locked` (RNF-020).
- Falha de gate bloqueia o merge; nunca silenciar `clippy` com `allow` sem justificativa em comentário.

## 4. Matriz de configurações de teste

| Eixo | Valores a cobrir |
|---|---|
| Sistema | Windows 11 22H2 (build 22621) e o mais recente; Windows 10 só se o ponto em aberto sobre Windows 10 for decidido |
| Escala (DPI) | 100%, 125%, 150%, 175%, 200%, 300%; escalas mistas entre monitores |
| Monitores | 1, 2 e 3; principal à direita/esquerda (coordenadas negativas); retrato e paisagem |
| Taxa de atualização | 60, 120, 144 Hz |
| Tema | claro, escuro, alto contraste; transparência do sistema ligada e desligada |
| Wallpaper | claro, escuro, alto contraste, com muita variação |
| Energia | tomada e bateria; economia de energia ativa |
| Aplicativos fixados | vazio, 10, 30, 60 |
| Idioma/região | formatos de data/hora distintos; idiomas de teclado distintos |
| Aplicativos | comuns, empacotados (MSIX/UWP), elevados (administrador) |
| Linux (Fase 7) | X11; Wayland KDE Plasma; Wayland GNOME |

Escolher subconjuntos por risco; documentar a combinação usada em cada relatório.

## 5. Estabilidade, recuperação e recursos

- **72 h contínuas** sem crash; crescimento de memória, handles e objetos GDI até 10% após aquecimento (RNF-007).
- **Recuperação:** com a barra nativa oculta (modo opcional, Fase 5), matar o processo, forçar crash e reiniciar o
  Explorer não pode deixar o sistema sem barra; a restauração é verificada em cada cenário (RNF-016, ADR-009).
- **Vazamento:** contagem de handles/GDI/USER no início e no fim de cada ciclo de teste; crescimento é defeito.
- **Config corrompida:** arquivo truncado, JSON inválido e versão desconhecida resultam em backup + padrão, sem crash.

## 6. Regressão visual

Capturas determinísticas da Dock por (tema, DPI, estado, estilo de ícone), comparadas com baseline aprovada pelo
mantenedor. A baseline só existe depois que os tokens deixarem de ser preliminares
([`DESIGN.md`](DESIGN.md)). Diferença acima do limiar exige revisão humana; nunca atualizar baseline sem aprovação.

## 7. Metodologia de benchmark

Aplica-se a **RNF-001..007 e RNF-017** ([`PRD.md`](PRD.md)). Os valores do PRD são metas; esta seção define como
medi-las.

### 7.1 Condições obrigatórias de medição

| Condição | Regra |
|---|---|
| Build | `release` (otimizado), nunca debug |
| Sistema | versão e build do SO registrados |
| Hardware | CPU, RAM, GPU e driver registrados |
| DPI | escala do(s) monitor(es) registrada |
| Taxa de atualização | 60, 120 ou 144 Hz, conforme o teste |
| Aplicativos fixados | número fixo e declarado (ex.: 10, 30) |
| Aquecimento | descartar a janela inicial (ex.: primeiros minutos) antes de medir |
| Duração | declarada por teste (ex.: 10 min em repouso; 72 h para estabilidade) |
| Repetições | mínimo de várias execuções; reportar a **mediana** e a dispersão |
| Ambiente | máquina sem outras cargas relevantes; mesmas condições entre comparações |

### 7.2 Métricas e ferramentas

| Meta | Métrica | Ferramenta (Windows) |
|---|---|---|
| RNF-001 memória | Private Bytes e Working Set em repouso | Performance Monitor, Process Explorer |
| RNF-002 CPU em repouso | média de uso de CPU em janela fixa sem interação | Performance Monitor, Windows Performance Recorder/Analyzer |
| RNF-003 animação | tempo de frame, FPS, frames perdidos | PresentMon; spans do `tracing` |
| RNF-004 GPU | uso de GPU em repouso e animando | Performance Monitor (contadores de GPU), PresentMon |
| RNF-005 inicialização | tempo do processo até a Dock visível (cold start) | Windows Performance Recorder/Analyzer; spans do `tracing` |
| RNF-006 responsividade | latência de hover e de clique até a ação | spans do `tracing`; captura de eventos |
| RNF-007 estabilidade | crash, memória, handles e GDI ao longo de 72 h | Process Explorer, Performance Monitor |
| RNF-017 energia | wakeups em repouso, timers ativos | Windows Performance Recorder/Analyzer |

Linux (Fase 7): ferramentas a avaliar; os mesmos princípios valem. Nenhuma ferramenta Linux está adotada.

### 7.3 Critérios

- Comparar cada medição com a meta correspondente do PRD; resultado dentro, fora ou inconclusivo, sempre com os
  números e as condições.
- Regressão de desempenho entre versões acima de limiar definido no relatório bloqueia release até ser
  explicada.
- Memória do renderizador de GPU pode conflitar com a meta de 20–50 MB (risco de produto): a PoC-02 mede isso
  antes de qualquer decisão de renderizador (ADR-010).

### 7.4 Perfis de cenário

| Cenário | Descrição |
|---|---|
| Repouso | Dock visível, sem interação, sem animação |
| Hover | cursor percorrendo a Dock (magnificação) |
| Uso real | abrir/focar aplicativos, alternar janelas |
| Pico | muitos itens e eventos de janela em rajada |
| Estabilidade | uso leve contínuo por 72 h |

### 7.5 Regra de registro

- **Não registrar resultado não medido.** Nenhum número aparece em README, PRD ou changelog como "resultado" sem
  relatório que o sustente.
- Cada rodada gera um relatório em `doc/benchmarks/` (pasta futura, ainda não existe) a partir de
  [`templates/TEMPLATE-benchmark-report.md`](templates/TEMPLATE-benchmark-report.md).
- Sem relatório, a meta continua sendo meta.

## 8. Checklist de code review

Revisão crítica (Opus; ver [`CLAUDE.md`](../CLAUDE.md)) é obrigatória para `unsafe`, FFI, threads e persistência.

| Área | Verificar |
|---|---|
| `unsafe` | existe só em `platform/` (adapter Windows; adapter Linux a partir da Fase 7), conforme ADR-004; cada bloco tem `// SAFETY:` com a invariante; escopo mínimo; sem `unsafe` em `core`, `config`, `animation`, `icons` |
| Handles | recurso do SO envolto em tipo RAII com `Drop`; nenhuma saída antecipada vaza handle; sem fechar handle duas vezes |
| Threads | thread de UI nunca bloqueia em chamada de SO; COM inicializado por thread; objetos de UI só no dono; comunicação por canais (ADR-012) |
| Corrida e retry | a mesma ação 2x ao mesmo tempo é segura; handler idempotente; sem estado compartilhado mutável sem proteção |
| Erros | sem `unwrap`/`expect` fora de teste e de invariante provada; erro tem causa e contexto; nunca `catch` vazio; falha chega ao log |
| Persistência | gravação atômica; validação na leitura; migração testada; backup |
| Performance | sem polling de alta frequência; sem alocação em caminho quente de animação; sem redraw sem mudança; ícone não reprocessado em animação |
| Plataforma | `cfg(target_os)` só em `platform/` e na composição; camadas compartilhadas sem dependência de SO |
| Segurança | caminho canonicalizado; entrada de config validada; nenhum comando vindo de config sem validação; log sem dado desnecessário (ver [`SECURITY.md`](../SECURITY.md)) |
| Documentação | requisito/ADR afetado atualizado; comentário curto e sobre o código; CHANGELOG quando relevante |
| Testes | teste novo para regra nova; teste de regressão para bug corrigido; o que não deu para provar está dito |

## 9. Defeitos

Defeitos são registrados com [`templates/TEMPLATE-bug-report.md`](templates/TEMPLATE-bug-report.md), informando
versão do SO, DPI, monitores e passos de reprodução. Vulnerabilidade **não** vai para issue pública: seguir
[`SECURITY.md`](../SECURITY.md).

## 10. Pendências

| Pendência | Origem |
|---|---|
| `cargo-deny` e `cargo-audit` entram no gate? | seção 3 |
| Limiar de regressão de desempenho e de diferença visual | seções 6 e 7.3 |
| Ferramenta e baseline de regressão visual | seção 6 |
| Suporte a Windows 10 (afeta a matriz) | `[PRECISA ESCLARECER: suportar Windows 10 22H2 (fim de suporte da Microsoft em out/2025) em modo degradado, ou só Windows 11?]` |
