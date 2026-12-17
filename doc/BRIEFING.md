# BRIEFING — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Briefing do produto.** Responde ao "por quê" e ao "para quem". O "o quê" verificável (requisitos, metas, roadmap) está no [PRD](PRD.md); o "como" está em [ARCHITECTURE](ARCHITECTURE.md), [STACK](STACK.md) e [DECISIONS](DECISIONS.md).
> **Estado:** documentação de fundação. Não existe código, `desktop/`, build nem release. Tudo abaixo é intenção planejada, não funcionalidade entregue.

> **Aviso de independência.** O WinMcDock é um projeto independente. **Não é um produto oficial da Apple nem da Microsoft** e não tem associação comercial com nenhuma das duas. "Dock" e "macOS" são referências de inspiração; nenhum ativo, ícone, marca ou fonte proprietária da Apple será usado.

## 1. Identificação

| Campo | Valor |
|---|---|
| Nome oficial | WinMcDock |
| Plataformas | **Windows** (primeira plataforma de implementação e validação: Windows 11 22H2, build 22621+) e **Linux** (planejado, Fase 7; X11 e Wayland) |
| Windows 10 | `[PRECISA ESCLARECER: suportar Windows 10 22H2 (fim de suporte da Microsoft em out/2025) em modo degradado, ou só Windows 11?]` — default proposto: só Windows 11 |
| Arquitetura de CPU | x64 primeiro nas duas plataformas; ARM64 futuramente |
| Categoria | Desktop Application · Desktop Customization · Productivity |
| Linguagem | Rust (edição 2024) |
| Executável | `windock.exe` (Windows) · `windock` (Linux) |
| Versão inicial planejada | `0.1.0` (SemVer; nada publicado) |
| Modelo | Local-first e offline-first: sem conta, sem login, sem nuvem, sem telemetria por padrão |
| Inspiração | Dock do macOS (Apple), adaptada às capacidades e limites de cada plataforma |
| Licença | MIT (arquivo `LICENSE`); dependências mantêm suas próprias licenças |
| Repositório | GitHub |

## 2. Contextualização

Quem usa Windows como sistema principal e gosta da experiência visual e comportamental da Dock do macOS não tem hoje uma alternativa nativa, leve e fiel a essa linguagem. A barra de tarefas do Windows limita personalização visual, posicionamento e comportamento dos ícones.

A **inspiração principal é a Dock da Apple**, adaptada às funcionalidades, necessidades e limitações técnicas do Windows (e, depois, do Linux). Não é cópia do macOS: o produto terá **identidade visual própria** (seção 11).

O projeto nasce como aplicação desktop **nativa e multiplataforma desde a arquitetura**. O Windows 11 é onde se implementa e valida primeiro; o Linux entra na Fase 7, sem presumir equivalência funcional com o Windows.

Existe uma prova de conceito descartada (Rust + Slint 1.19.1 no Windows): janela nativa sem borda, transparente e sobreposta, com ícones provisórios, posição fixa e gradientes simples. Ela é só indício de viabilidade; nenhum requisito é considerado provado. **Não é base de código e não há benchmark validado.**

## 3. Problema identificado

| Limitação da barra de tarefas | Efeito para o usuário |
|---|---|
| Personalização visual restrita | Aparência única, sem controle de material, tamanho ou espaçamento |
| Posicionamento pouco flexível | Barra presa à borda, sem modo flutuante e compacto |
| Interação dos ícones estática | Sem magnificação progressiva nem animações naturais |
| Aproveitamento da área de trabalho | Faixa reservada fixa, visualmente pesada |
| Controles dispersos | Aplicativos, janelas e controles do sistema em áreas separadas |

## 4. Oportunidade de produto

- Há público que prefere a experiência da Dock do macOS e usa Windows como sistema principal.
- O mercado de personalização desktop valoriza fidelidade visual, mas soluções pesadas (runtimes web embarcados) são ruins para um processo que roda o dia todo.
- Diferencial pretendido: **fidelidade visual + integração nativa + eficiência computacional**, juntas.
- Uma base arquitetural multiplataforma abre o Linux sem reescrever domínio, animação e design system.

## 5. Proposta de solução

Uma **Dock flutuante, única e compacta**, centralizada na borda inferior, que integra no mesmo container: Menu Iniciar, Pesquisa, aplicativos fixados e em execução, indicadores, controles do sistema, relógio e data. Não é só um launcher: é integração com o sistema (janelas, ícones reais, monitores, DPI, áudio, rede), com animação fluida e baixo consumo.

Princípios: aplicação nativa em Rust; monólito modular de um processo; renderização sob demanda; coexistência com a barra nativa; só APIs documentadas como caminho principal; fallback visível quando a plataforma não oferece o recurso.

## 6. Público-alvo

| Segmento | O que busca |
|---|---|
| Usuários do Windows focados em produtividade | Acesso rápido a aplicativos e janelas, sem fricção |
| Entusiastas de personalização desktop | Controle de aparência e comportamento |
| Apreciadores de interfaces minimalistas | Uma barra única, discreta, sem ruído |
| Desenvolvedores | Alternar rápido entre editor, terminal, navegador e ferramentas |
| Quem aprecia o visual do macOS | Dock com magnificação e vidro, em Windows |
| Usuários de Linux (futuro) | Mesma experiência em X11/Wayland, com limites documentados |

Personas detalhadas ficam no [PRD](PRD.md).

## 7. Objetivo geral

Entregar uma Dock desktop nativa, elegante e leve, com identidade visual própria inspirada na Dock da Apple, que concentre acesso a aplicativos, janelas e controles do sistema em uma interface flutuante estável, para uso contínuo ao longo do dia.

## 8. Objetivos específicos

1. Reproduzir uma Dock unificada (um único container) com vidro translúcido e magnificação progressiva.
2. Usar os **ícones reais** dos aplicativos instalados, com normalização visual (Native, Rounded, Glass) e cache.
3. Refletir o estado real do sistema (aplicativos em execução, janelas, relógio), sem simular nada.
4. Manter consumo de recursos mínimo e renderização sob demanda (metas no [PRD](PRD.md), RNF-001 a RNF-004).
5. Isolar o que é específico de plataforma em uma camada de abstração com capacidades e fallbacks.
6. Operar 100% local e offline, sem privilégio administrativo e sem telemetria por padrão.
7. Permitir personalização gradual (tokens, tema, comportamento) com persistência local segura.
8. Preparar distribuição via GitHub Releases (Windows primeiro, Linux depois).

## 9. Referências visuais e comportamentais

| Referência | Uso |
|---|---|
| Dock do macOS (Apple) | Inspiração de **linguagem**: barra flutuante, magnificação, indicadores discretos, vidro. Nenhum ativo da Apple é reaproveitado |
| Referência visual inicial do mantenedor | Composição da Dock unificada (apps fixados, em execução, divisor, controles, relógio) e tema Dark Glass |
| Barra de tarefas do Windows 11 | Referência de coexistência e de comportamento esperado do sistema |
| Protótipo descartado (Slint) | Só indício de viabilidade; nenhum requisito é considerado provado; sem valor de design |

Aplicativos que aparecem na referência (Chrome, Explorador de Arquivos, WhatsApp, Discord, Spotify, GitHub Desktop, Visual Studio Code, Cursor) são **exemplos visuais**, não uma lista fixa.

As quatro referências visuais do mantenedor estão em [`assets/`](../assets/) (imagens de 16/dez/2026). Leitura e o que delas vira regra: [DESIGN](DESIGN.md), seção 2.1.

Direção visual e tokens: [DESIGN](DESIGN.md).

## 10. Diferenciais competitivos

| Diferencial | Como se sustenta |
|---|---|
| Fidelidade visual com identidade própria | Design system próprio; sem copiar o macOS nem usar ativos Apple |
| Nativo de verdade | Rust + APIs do sistema; sem runtime web embarcado |
| Baixo consumo | Metas explícitas de memória, CPU e GPU em repouso; sem polling de alta frequência |
| Dock realmente unificada | Aplicativos e controles do sistema no mesmo container |
| Honestidade técnica | Capacidades e fallbacks documentados; nada de simular estados |
| Privacidade | Local-first, sem conta, sem telemetria por padrão |
| Multiplataforma por arquitetura | Camada de abstração desde o início; Linux planejado |

## 11. Identidade visual e estratégia multiplataforma

**Identidade visual própria.** A Dock da Apple é a inspiração da linguagem; o WinMcDock não copia a interface do macOS integralmente. Características-alvo: uma barra horizontal flutuante e compacta; bordas arredondadas; fundo translúcido com efeito de vidro e backdrop blur quando tecnicamente disponível; contorno discreto; sombras suaves; espaçamento consistente; indicadores de execução discretos; animações fluidas; magnificação progressiva. Evitar efeitos excessivos, sombras pesadas e reflexos artificiais. Não há barra separada para a bandeja do sistema.

**Ícones.** Preservam a identidade original de cada aplicativo (nunca ícones proprietários da Apple). Três estilos planejados: **Native**, **Rounded** (padrão proposto) e **Glass** (opcional, depende de validação). Detalhes em [DESIGN](DESIGN.md) e ADR-015 em [DECISIONS](DECISIONS.md).

**Multiplataforma.** Camadas compartilhadas (core, presentation, animation, config, design system, ícones) e uma camada de abstração de plataforma com adapters Windows e Linux. O Linux (X11 e Wayland; KDE Plasma e GNOME avaliados) não presume equivalência com o Windows; cada recurso é Suportado, Degradado ou Indisponível por ambiente. Arquitetura em [ARCHITECTURE](ARCHITECTURE.md); matriz de compatibilidade em [PLATFORM-INTEGRATION](PLATFORM-INTEGRATION.md).

Dimensões definitivas virão do mantenedor; os tokens atuais são **valores preliminares e configuráveis**.

## 12. Escopo inicial

**Dentro (Fases 1–3 e marco 0.1.0 proposto, só Windows x64):**

- Dock flutuante, unificada, com vidro e magnificação.
- Ícones reais com cache e fallback.
- Aplicativos fixados e em execução, abertura, foco e alternância de janelas, indicadores reais, menu de contexto.
- Persistência local versionada.
- Relógio e data reais.

**Depois (Fases 4–7):** controles do sistema, calendário, múltiplos monitores, auto-hide, configurações, drag and drop, inicialização automática, ocultação reversível da barra nativa, qualidade e distribuição completas, Linux.

**Fora de escopo:** ver seção "Fora de escopo e backlog" do [PRD](PRD.md).

## 13. Restrições técnicas

| Restrição | Consequência |
|---|---|
| Aplicação nativa em Rust | Runtimes web embarcados, backend HTTP local, banco relacional e nuvem obrigatória são proibidos (lista em [STACK](STACK.md)) |
| Sem privilégio administrativo para funções comuns | Persistência por usuário; sem alterar o sistema de forma permanente |
| Sem injeção em processos de terceiros | Sem hooks in-process; apenas APIs documentadas |
| Sem API pública para parte do shell | Bandeja de terceiros, badges e notificações de outros apps podem ficar fora de escopo (PoC-11, PoC-14) |
| Restrições de foreground do Windows | Foco de janelas pode ser limitado (PoC-07) |
| Backdrop blur depende de build do Windows | Fallback visual obrigatório (PoC-04) |
| Wayland/GNOME limitam clientes comuns | Suporte Linux pode ser degradado (PoC-17) |
| Licença do Slint | Atribuição obrigatória ou licença comercial; GPLv3 conflitaria com a intenção MIT (ADR-003) |

## 14. Premissas

- Windows 11 22H2 (build 22621+), Explorer padrão, coexistência com a barra nativa.
- APIs documentadas do Windows bastam para o núcleo do produto; o que não for coberto é cortado ou degradado, não improvisado.
- O mantenedor fornece as referências visuais e as dimensões definitivas.
- O Slint será validado por PoC antes de virar decisão; existe plano B (janela Win32 própria com Direct2D/DirectComposition).
- Cada fase só começa com autorização explícita do mantenedor.

## 15. Riscos

Riscos de produto e técnicos principais; mitigação detalhada em [ARCHITECTURE](ARCHITECTURE.md) e no [PRD](PRD.md).

| # | Risco | Mitigação planejada |
|---|---|---|
| 1 | Slint sem controle suficiente de HWND, transparência, click-through ou backdrop | PoC-01/03/04; plano B com ADR novo |
| 2 | Licença do Slint (atribuição ou comercial; GPL incompatível com MIT) | ADR-003 com decisão explícita |
| 3 | Restrições de foreground impedem foco confiável | PoC-07; fallback e comportamento documentado |
| 4 | Blur real indisponível ou incompatível com janela transparente | PoC-04; fallback visual consistente |
| 5 | Sem API pública para bandeja, badges e notificações de terceiros | Escopo reduzido; RF-018 como Pesquisa |
| 6 | Ocultar a barra nativa pode deixar o sistema sem barra se o app cair | Opt-in, reversível, restauração em falha (ADR-009) |
| 7 | Atualizações do Windows mudam comportamento não contratual | Preferir APIs documentadas; testes de regressão |
| 8 | Meta de memória (20–50 MB) incompatível com renderizador GPU | Medir na PoC-02 antes de fixar |
| 9 | DPI misto e coordenadas negativas em multi-monitor | Testes dedicados; unidades lógicas |
| 10 | Antivírus/SmartScreen sem assinatura de código | `[PRECISA ESCLARECER: assinar binários? com qual certificado?]` |
| 11 | Marca: "Mc" no nome e semelhança visual com a Apple | Sem ativos Apple; `[PRECISA ESCLARECER: revisão do nome WinMcDock quanto a marcas registradas]` |

## 16. Indicadores de sucesso

**Metas técnicas (não são resultados medidos):** memória, CPU, GPU, FPS, inicialização, responsividade e estabilidade em RNF-001 a RNF-007 do [PRD](PRD.md); metodologia de medição em [QUALITY](QUALITY.md).

**Indicadores de produto (sem número até haver decisão):**

| Indicador | Como se observa |
|---|---|
| Fidelidade da experiência | Revisão visual do mantenedor contra a referência e os tokens |
| Estabilidade em uso contínuo | Execução prolongada sem falha nem crescimento de recursos (RNF-007) |
| Cobertura dos requisitos "Deve" por fase | Critérios de aceite do PRD atendidos ao fechar cada fase |
| Confiança de instalação | Artefatos com checksum SHA-256 e política de segurança clara |
| Adoção | `[PRECISA ESCLARECER: qual métrica de adoção acompanhar (ex.: downloads em GitHub Releases) e se há meta?]` |

## 17. Visão de evolução do produto

| Etapa | Foco |
|---|---|
| Fase 0 | Fundação documental (atual) |
| Fases 1–3 | Dock funcional no Windows: janela, visual, integração com aplicativos |
| Marco 0.1.0 (proposta) | Windows x64 com Fases 1–3, relógio/data e mínimo de qualidade e distribuição |
| Fases 4–5 | Sistema e experiência de desktop completa |
| Fase 6 | Qualidade, benchmarks e distribuição |
| Fase 7 | Linux (X11 e Wayland) com capacidades e fallbacks por ambiente |
| Pós-0.1.0 | Launcher de aplicativos, pré-visualização de janelas, notificações e badges se viáveis, ARM64 |

Roadmap detalhado e critérios de saída: [PRD](PRD.md).
