<p align="center">
  <img src="assets/references/identidade/%C3%8Dcone%20Pixelado%20de%20Janela%20Azul%20Brilhante-1.png" alt="Ícone do WinMcDock" width="240">
</p>

# WinMcDock

Dock desktop nativa, flutuante e de baixo consumo, inspirada na Dock do macOS e adaptada ao Windows.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Status: Fase 0 — só documentação.** Este repositório ainda não contém código, binário, instalador nem release. Tudo o que está descrito abaixo é **planejado**.

## Visão

WinMcDock é uma aplicação desktop nativa que reúne em **uma única barra flutuante** o acesso aos aplicativos, o gerenciamento de janelas, os indicadores de execução e os controles do sistema. Não é só um launcher: é uma alternativa moderna, minimalista e personalizável à barra de tarefas tradicional.

A identidade visual é própria, **inspirada** na linguagem da Dock do macOS: container compacto, bordas arredondadas, vidro translúcido, indicadores discretos e magnificação progressiva dos ícones. Não copia a interface do macOS e não usa ativos da Apple.

## Motivação

A barra de tarefas do Windows é limitada em personalização visual, posicionamento e comportamento dos ícones. Quem prefere a experiência da Dock do macOS, mas usa Windows, não tem hoje uma opção que una fidelidade visual, integração nativa e eficiência. O diferencial pretendido é essa combinação, sem arquitetura pesada para um programa que fica aberto o dia todo. Detalhes em [`doc/BRIEFING.md`](doc/BRIEFING.md).

## Funcionalidades planejadas

| Funcionalidade | Requisito |
|---|---|
| Dock flutuante única, centralizada, sem borda de janela | RF-001, RF-002 |
| Ícones reais dos aplicativos, com estilos Native, Rounded e Glass | RF-003, RF-021 |
| Aplicativos fixados e em execução, abertura e alternância de janelas | RF-004, RF-005 |
| Dynamic Magnification (magnificação progressiva ao passar o mouse) | RF-006 |
| Indicadores de execução e menu de contexto | RF-007, RF-008 |
| Relógio, data e calendário; controles do sistema (volume, rede, bateria, idioma) | RF-010, RF-011 |
| Múltiplos monitores, auto-hide, inicialização com o sistema, drag and drop | RF-009, RF-012..RF-014 |
| Personalização e persistência local | RF-015, RF-017 |
| Capacidades por plataforma com degradação segura | RF-022 |
| Suporte a Linux (X11 e Wayland) e distribuição via GitHub Releases | RF-023, RF-024 |

Lista completa, prioridades e critérios de aceite: [`doc/PRD.md`](doc/PRD.md). Itens de pesquisa (notificações e badges de terceiros, RF-018; estilo Glass) e as miniaturas dependem de provas de conceito (PoC) e podem não ser viáveis.

## Plataformas

| Plataforma | Situação |
|---|---|
| **Windows 11** 22H2+ (build 22621+), x64 | Primeira plataforma de implementação e validação |
| Windows ARM64 | Futuro |
| **Linux** (X11 e Wayland; KDE Plasma e GNOME avaliados), x64 | Planejado para a Fase 7; sem presumir equivalência com o Windows |
| Linux ARM64 | Futuro |

O suporte a Windows 10 está em aberto: `[PRECISA ESCLARECER: suportar Windows 10 22H2 (fim de suporte da Microsoft em out/2025) em modo degradado, ou só Windows 11?]`

## Stack

Rust (edição 2024) com Cargo. No Windows: `windows` (windows-rs), Win32, Shell API, DWM e Core Audio. Persistência em JSON versionado, logs locais com `tracing`. A UI declarativa **Slint** é uma proposta condicionada a provas de conceito e à escolha de licença (a licença do Slint exige atenção: ver ADR-003). Sem Electron, WebView, Chromium, servidor local nem banco de dados. Detalhe em [`doc/STACK.md`](doc/STACK.md).

## Arquitetura resumida

Monólito modular, um processo. As camadas compartilhadas não conhecem o sistema operacional; cada plataforma tem um adapter.

```mermaid
flowchart TD
    APP[application] --> PRES[presentation]
    APP --> PLAT[platform]
    PRES --> CORE[core]
    PRES --> ANIM[animation]
    PLAT --> WIN[adapter Windows]
    PLAT --> LIN[adapter Linux futuro]
    CFG[config] --> CORE
    ICO[icons] --> CORE
    ANIM --> CORE
    PLAT --> CORE
```

Detalhe em [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md).

## Metas de engenharia

Metas preliminares, **não resultados medidos**: memória em repouso entre 20 e 50 MB, CPU em repouso próxima de zero, animações a 60 FPS ou mais, inicialização abaixo de 1 s e 72 h de estabilidade. Definição e metodologia em [`doc/PRD.md`](doc/PRD.md) e [`doc/QUALITY.md`](doc/QUALITY.md).

## Roadmap

| Fase | Nome | Status |
|---|---|---|
| 0 | Product Foundation | Em andamento (única autorizada) |
| 1 | Desktop Foundation | Não autorizada |
| 2 | Visual Foundation | Não autorizada |
| 3 | Application Integration | Não autorizada |
| 4 | System Integration | Não autorizada |
| 5 | Desktop Experience | Não autorizada |
| 6 | Quality and Distribution | Não autorizada |
| 7 | Linux Integration | Não autorizada |

Cada fase só começa com autorização explícita do mantenedor. O marco `0.1.0` proposto (só Windows x64) está em [`doc/PRD.md`](doc/PRD.md).

## Distribuição planejada

Futuramente via **GitHub Releases**, com SHA-256 para cada artefato e versionamento semântico. Windows: instalador EXE e ZIP portátil (x64; ARM64 depois). Linux: AppImage, DEB e RPM (x64; ARM64 depois). Nada foi publicado.

## Documentação

Índice central: [`doc/README.md`](doc/README.md). Principais:

| Documento | Conteúdo |
|---|---|
| [`doc/BRIEFING.md`](doc/BRIEFING.md) | Problema, público, objetivos |
| [`doc/PRD.md`](doc/PRD.md) | Requisitos, roadmap, marco 0.1.0 |
| [`doc/ARCHITECTURE.md`](doc/ARCHITECTURE.md) | Camadas, módulos, threads |
| [`doc/DESIGN.md`](doc/DESIGN.md) | Design system e tokens |
| [`doc/DECISIONS.md`](doc/DECISIONS.md) | Registro de decisões (ADR) |
| [`SECURITY.md`](SECURITY.md) | Segurança e privacidade |
| [`CLAUDE.md`](CLAUDE.md) · [`AGENTS.md`](AGENTS.md) | Regras para agentes de IA |

## Requisitos futuros de desenvolvimento

Planejados para a Fase 1; **nada disso é necessário hoje** e não há comando funcional neste repositório:

- Toolchain Rust estável (versão mínima fixada na Fase 1) e Cargo.
- Windows 11 com Windows SDK e Build Tools do MSVC (alvo `x86_64-pc-windows-msvc`).
- Para Linux, na Fase 7: toolchain do alvo `x86_64-unknown-linux-gnu` e bibliotecas de sistema a definir.

## Contribuição

Ainda não aberta. `[PRECISA ESCLARECER: o projeto aceitará contribuições externas? com qual processo?]`

## Licença

[MIT](LICENSE). Dependências mantêm suas próprias licenças; a compatibilidade é verificada por ADR antes de qualquer adoção.

## Aviso de independência

WinMcDock é um projeto independente. **Não é um produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.** Apple, macOS, Microsoft e Windows, assim como as demais marcas citadas, pertencem aos seus respectivos donos. O projeto não usa ativos, ícones nem marcas da Apple.
