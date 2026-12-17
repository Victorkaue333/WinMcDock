# PROJECT_CONTEXT — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> O **"porquê"** do projeto, em camada fina. Detalhe do problema, público e riscos: [`doc/BRIEFING.md`](doc/BRIEFING.md). O "o quê" (requisitos, metas, roadmap): [`doc/PRD.md`](doc/PRD.md). Regras para agentes: [`CLAUDE.md`](CLAUDE.md).
> O WinMcDock é independente: não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## Problema

A barra de tarefas do Windows limita personalização visual, posicionamento e comportamento dos ícones. Há quem prefira a experiência da Dock do macOS, mas usa Windows como sistema principal e não tem uma alternativa nativa, leve e fiel a essa linguagem.

O WinMcDock **não é só um launcher**: é uma aplicação integrada ao sistema, que reúne aplicativos, janelas e controles do sistema em uma única interface flutuante. Inspiração principal: a Dock da Apple, adaptada às capacidades e limites do Windows (Linux depois), com **identidade visual própria**.

## Para quem

Usuários do Windows interessados em produtividade, personalização desktop e interfaces minimalistas; desenvolvedores; quem aprecia o visual do macOS. Usuários de Linux entram na Fase 7. Personas completas no [PRD](doc/PRD.md).

## Proposta de valor

1. **Fidelidade visual com identidade própria** — Dock única, vidro, magnificação progressiva.
2. **Nativo e leve** — Rust, sem runtime web embarcado, renderização sob demanda, uso de recursos mínimo em repouso.
3. **Integração real** — ícones reais dos aplicativos, janelas, monitores e DPI; nada de estados simulados.
4. **Privacidade por padrão** — local-first, offline-first, sem conta e sem telemetria por padrão.
5. **Honestidade técnica** — o que a plataforma não oferece (bandeja de terceiros, badges) é declarado como limite, não prometido.

## Objetivos

- Entregar uma Dock desktop nativa, elegante e estável para uso contínuo.
- Validar primeiro no Windows 11 e preparar a arquitetura para o Linux desde o início.
- Distribuir por GitHub Releases (Windows: EXE e ZIP; Linux: AppImage, DEB e RPM), com checksums.
- Marco proposto **0.1.0**: só Windows x64 (aguarda aval do mantenedor). Roadmap e critérios de saída no [PRD](doc/PRD.md).

Este ciclo **não busca receita**: o objetivo é validar o produto e a base técnica.

## Hipóteses a validar

| # | Hipótese | Como se valida |
|---|---|---|
| H1 | Slint dá controle suficiente de janela, transparência, click-through e backdrop no Windows | PoC-01, PoC-03, PoC-04 |
| H2 | A meta de 20 a 50 MB em repouso é compatível com o renderizador escolhido | PoC-02 |
| H3 | Blur real do DWM combina com janela transparente do Slint, com fallback aceitável | PoC-04 |
| H4 | Foco e restauração de janelas funcionam de forma confiável apesar das regras de foreground | PoC-07 |
| H5 | Uma Dock unificada com magnificação atrai quem hoje não usa alternativa à barra nativa | `[PRECISA ESCLARECER: como validar o interesse do público (ex.: feedback de testadores, downloads)?]` |
| H6 | O Linux (X11 e Wayland) é viável com capacidades e fallbacks por ambiente | PoC-15 a PoC-18 |

Pendências técnicas detalhadas em [`doc/PLATFORM-INTEGRATION.md`](doc/PLATFORM-INTEGRATION.md).

## Métricas de sucesso

Metas técnicas (memória, CPU, GPU, FPS, inicialização, estabilidade) estão no [PRD](doc/PRD.md), RNF-001 a RNF-007. **São metas preliminares, ainda não medidas**; a metodologia está em [`doc/QUALITY.md`](doc/QUALITY.md).

Métricas de produto: fidelidade visual aprovada pelo mantenedor, estabilidade em uso prolongado e requisitos "Deve" de cada fase atendidos. Adoção: `[PRECISA ESCLARECER: qual métrica de adoção acompanhar (ex.: downloads em GitHub Releases) e se há meta?]`

## Escopo

**Dentro (planejado):**
- Dock flutuante e unificada; vidro; magnificação; ícones reais com normalização (Native, Rounded, Glass).
- Aplicativos fixados e em execução; foco e alternância de janelas; indicadores reais; menu de contexto.
- Relógio e data; depois controles do sistema, múltiplos monitores, auto-hide, configurações.
- Persistência local versionada; camada de abstração de plataforma; Linux na Fase 7.

**Fora:**
- Runtimes web embarcados, backend local, banco relacional, nuvem, conta, telemetria por padrão.
- Ativos ou marcas da Apple; injeção em processos de terceiros; encerrar o Explorer.
- O que não tem API pública (ícones da bandeja de terceiros, badges alheios): registrado como limite no [PRD](doc/PRD.md).

## Riscos e dependências

| Risco ou dependência | Resumo |
|---|---|
| Slint | Controle de HWND e backdrop a validar; licença exige atribuição (ou comercial); GPLv3 conflita com MIT (ADR-003) |
| APIs não contratuais | Menu Iniciar e a barra nativa podem mudar com atualizações do Windows |
| Foreground | Foco de janelas pode ser limitado pelo sistema |
| Backdrop blur | Depende de build do Windows; fallback obrigatório |
| Barra nativa | Ocultar é opt-in e reversível; falha não pode deixar o sistema sem barra (ADR-009) |
| Distribuição | Sem assinatura de código, antivírus e SmartScreen podem alertar |
| Marca | Nome e semelhança visual com a Apple pedem revisão de marcas |
| Linux | Wayland e GNOME limitam clientes comuns; suporte pode ser degradado |

Lista completa de riscos e mitigações: [BRIEFING](doc/BRIEFING.md). Decisões: [`doc/DECISIONS.md`](doc/DECISIONS.md). Stack: [`doc/STACK.md`](doc/STACK.md).

## Estado

Fase 0 — Product Foundation: só documentação; não existe código, `desktop/`, build nem release. Toda fase seguinte exige autorização explícita do mantenedor.
