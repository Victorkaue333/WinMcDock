# DESIGN.md — WinMcDock

Design System do WinMcDock: o que a Dock é visualmente, quais tokens a descrevem e o que nunca fazer. Vale para
quem desenha, para quem implementa e para agentes de IA.

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Status:** documento de planejamento. Nada aqui está implementado — não existe código, `desktop/` nem tela.
> Os valores numéricos são **preliminares e NÃO aprovados**; a escolha das dimensões definitivas é do mantenedor
> (ver [Decisões visuais pendentes](#decisões-visuais-pendentes)).
> Ordem de precedência: referências visuais do mantenedor → este arquivo → implementação. Em divergência entre
> este arquivo e `PRD.md` sobre requisito, vale o `PRD.md`; sobre arquitetura, `ARCHITECTURE.md`; sobre
> decisão, `DECISIONS.md`.
> WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

---

## 1. Princípios

1. **Identidade própria, inspirada na Dock da Apple.** A Dock do macOS é a inspiração; o WinMcDock não copia a
   interface do macOS. Fidelidade é de linguagem (container flutuante, vidro, magnificação), não de pixel.
2. **Uma única barra.** Um container horizontal flutuante. Nunca uma segunda barra para a bandeja ou para os
   controles do sistema; a separação é interna (espaço ou divisor discreto).
3. **O ícone do aplicativo é do aplicativo.** Usa-se o ícone real instalado; a Dock normaliza geometria e
   margem, nunca redesenha a marca (seção 7).
4. **Minimalismo.** Sem sombra pesada, sem reflexo artificial exagerado, sem efeito que não carregue
   informação. Na dúvida, menos.
5. **Token, nunca número solto.** Toda dimensão, cor, opacidade e duração sai de um token; nada literal no
   componente. Unidade lógica (DIP), escalada pelo DPI do monitor.
6. **Movimento barato e interrompível.** Animação por tempo, sem loop ocioso, com redução de movimento
   (RNF-003, RNF-004, RNF-017).
7. **Degrada sem quebrar.** Sem backdrop blur real, a Dock continua legível e consistente com fallback
   (seção 8). A UI só oferece o que a plataforma suporta (RF-022).
8. **Acessível por padrão.** Teclado, foco visível, contraste, escala de texto, alto contraste (RNF-011).
9. **Referência visual não é código.** Protótipos e a PoC descartada (Slint 1.19.1) orientam o desenho; não são base.

## 2. Fontes da verdade

| O quê | Onde |
|---|---|
| Referências visuais do mantenedor | [`assets/`](../assets/) — leitura na seção 2.1 |
| Tokens (definição e faixas) | este arquivo, seção 4 |
| Tokens (implementação futura) | `desktop/ui/` (futura; arquivos `.slint`, se o ADR-003 for aprovado) |
| Requisitos de tela (RF-001..008, RF-015, RF-021) | [`PRD.md`](PRD.md) |
| Módulos `presentation/`, `animation/`, `icons/` | [`ARCHITECTURE.md`](ARCHITECTURE.md) |
| Detalhe técnico do blur, backdrop e DPI por plataforma | [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) |
| Decisões (ADR-008 vidro, ADR-010 renderizador, ADR-015 ícones) | [`DECISIONS.md`](DECISIONS.md) |
| Metas de memória, CPU, GPU e FPS | [`PRD.md`](PRD.md) (RNF) · metodologia em [`QUALITY.md`](QUALITY.md) |

### 2.1 Leitura das referências visuais (`assets/`)

Quatro imagens de conceito do mantenedor (16/dez/2026). São direção visual, não especificação de pixel nem lista de
funcionalidades: o que não tem requisito no PRD não entra só por aparecer nelas.

| Observado nas referências | Como entra no WinMcDock |
|---|---|
| Uma barra única, escura e translúcida, sobre wallpaper escuro | Confirma container único e tema prioritário Dark Glass |
| Pontas em **cápsula** (raio ≈ metade da altura) | Conflita com `dock.radius` 20–24 DIP do briefing → pendência abaixo; nenhum valor consolidado |
| Contorno fino e luminoso, levemente colorido | Borda de 1 DIP; intensidade do brilho é pendência (ver reflexo, abaixo) |
| Ordem: Iniciar · Pesquisa · apps · divisor · seta da bandeja · microfone · idioma (`POR PTB2`) · rede · volume · divisor · hora e data em duas linhas | Confirma a anatomia da seção 3 e o RF-002/RF-011. A seta da bandeja depende da PoC-14 (sem API pública para ícones de terceiros); microfone, rede e volume dependem das PoC-09/PoC-10 |
| Ícones nativos soltos (imagens 1 e 4) e ícones em ladrilho arredondado (imagens 2 e 3) | Estilos Native e Rounded da seção 7 |
| Ponto pequeno abaixo dos apps em execução | Indicador de execução (RF-007) |
| Badges vermelhos (`9+`, `3`) | **Ilustrativos.** RF-018 é Pesquisa (PoC-11): sem contador inventado ou simulado |
| Reflexo colorido forte abaixo da barra | **Ilustrativo, não obrigatório** (decidido pelo mantenedor em `high-fidelity/README.md`, 17/dez/2026). Fica fora da 0.1.0; o contorno vira um realce sutil na borda (seção 2.3) |
| Ícone com mesmo app repetido (ex.: duas instâncias do navegador) | Agrupamento de janelas por app (RF-004/RF-005, PoC-06) decide se aparece um ou vários |

Os nomes de aplicativos nas imagens são exemplos, não lista fixa. Logotipos de terceiros pertencem aos donos.

Também em `assets/references/`, todos de baixa fidelidade (conteúdo e organização, não medida):

- `control-center/`: 11 telas do Control Center.
- `dock/`: 5 variações da Dock.
- `popovers/`: 9 popovers.
- `system-tray/`: o menu da bandeja.

Ícones de letra, glifos ausentes (`▯`), badges e rodapés "wireframe"/"conceito" são anotação de wireframe e não
entram no app.

### 2.2 Referências de direção (16/dez/2026)

Conceito e método, nunca cópia. O WinMcDock mantém identidade própria.

| Referência | Usar para |
|---|---|
| [Apple Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/) | minimalismo, hierarquia, materiais translúcidos, animação natural, tipografia, organização dos controles |
| [Meta Astryx](https://astryx.atmeta.com/) ([repo](https://github.com/meta/astryx)) | tokens semânticos, primitivas × componentes compostos, estados de interação, tematização, acessibilidade. **Sem React, StyleX ou runtime web**: conceitos adaptados ao Slint nativo |
| Muse (Meta) — capturas em `inspiration/muse/` | Control Center: janela compacta, sidebar, grupos arredondados, superfícies neutras, separadores discretos, controles compactos, seletor de cor |
| [Linear](https://linear.app/) | hierarquia e densidade visual |
| [Raycast](https://www.raycast.com/) | experiência desktop, pesquisa e controles compactos |

### 2.3 Alta fidelidade e inspiração (17/dez/2026)

`assets/references/high-fidelity/` traz conceitos de acabamento da Dock, que não são capturas de implementação, e
`assets/references/inspiration/` traz capturas externas. Nenhuma das duas pastas define tela do WinMcDock. As pastas
`components/`, `dark/`, `interactions/` e `light/` estão reservadas, sem mockup aprovado.

| Arquivo | Observado | Como entra |
|---|---|---|
| `high-fidelity/dock/glass-minimal.webp` | cápsula, ícones nativos soltos, contorno claro fino com realce no topo, divisor antes da seta da bandeja e antes do relógio | referência do preset **Minimal** e do estilo Native |
| `high-fidelity/dock/glass-colorful.webp` · `glass-reflective.webp` | ícones em ladrilho escuro arredondado; contorno com brilho que muda de cor ao longo da borda; reflexo forte | referência do preset **Modern Glass** e do estilo Rounded. Reflexo e brilho são opcionais (fora da 0.1.0) |
| `high-fidelity/dock/frosted-glass.webp` | vidro mais leitoso, borda luminosa contínua | referência do preset **Classic Frosted** |
| `high-fidelity/dock/desktop-context.webp` | Dock menor flutuando **acima** da barra nativa, que segue visível; indicador em pílula curta e indicador ativo mais largo em azul | confirma a coexistência com a barra nativa (sem ocultá-la por padrão). O indicador do app em foco é uma pílula mais larga com `color.accent`; os demais são pontos neutros. Esta captura mostra só apps, mas a regra continua: apps e controles no mesmo container |
| `inspiration/apple/classic-dock.webp` · `modern-dock.webp` | container cinza translúcido com raio moderado; ponto sob apps abertos; separador antes dos recentes | geometria, material e movimento (conceito) |
| `inspiration/muse/settings-dark.webp` · `settings-light.webp` | título da sidebar em negrito; itens com ícone de traço de 16 px + rótulo; item selecionado em pílula preenchida; anel de foco azul visível no escuro; título da página no topo; rótulo de seção em texto secundário **fora** do grupo; grupo em `surface` com raio ~16, linhas com título + subtítulo e divisor interno fino; link e progresso em accent | estrutura do Control Center (seção 15) |

Em todos os conceitos da Dock, badges (`9+`, `3`) e reflexos são ilustrativos, como na seção 2.1.

## 3. Anatomia

Um único container, da esquerda para a direita:

1. Menu Iniciar do Windows: a marca 2x2 do botão Iniciar do sistema, em azul (gradiente `#1F9CF0` → `#0078D4`),
   desenhada em vetor, sem bloco atrás, a ~60% da caixa do ícone
2. Pesquisa: glifo de lupa (Segoe Fluent, `text-primary`), sem bloco, no mesmo tamanho visual da marca do Iniciar
3. Visão de Tarefas (Win+Tab): glifo, mesmo tratamento da Pesquisa
4. Aplicativos fixados
5. Aplicativos em execução (não fixados)
6. **Lixeira**: ícone de sistema (vazia/cheia), no fim da área de apps, como a Lixeira da Dock do macOS; clique abre
   a pasta, menu de contexto tem "Esvaziar Lixeira" com a confirmação do Windows
7. Divisor interno discreto
8. Controles e indicadores do sistema numa **cápsula compacta** só deles (preenchimento um pouco mais claro que a
   Dock, raio total, glifos menores), na ordem: seta **"^" Mostrar ícones ocultos** | divisor curto | rede | volume |
   microfone | idioma | bateria; microfone e bateria só aparecem quando a capacidade existe (bateria presente; controle
   de microfone implementado). Clique em volume, rede e idioma abre painéis próprios da Dock (os painéis do Windows
   ancoram no lugar da barra nativa); roda sobre o volume ajusta o volume. Botão direito: Dispositivos de saída, Mixer
   de volume, Bluetooth, Configurações de som, Rede e Internet (páginas do Configurações). A seta abre o painel de
   ícones ocultos do próprio Windows (Win+B, Enter) em todos os modos, reposicionado centrado acima da seta da Dock;
   no modo "barra principal" a barra nativa é mostrada sem ativar só do Win+B até o painel receber o foco (cerca de 100 ms) e volta a ser oculta. Os ícones de terceiros não são listados (PoC-14). O relógio fica fora da cápsula, à direita
9. Relógio e data
10. Divisor vertical discreto + botão **Mostrar área de trabalho** (RF-025): estreito, sem ícone de app; realce de
   hover e tooltip "Mostrar área de trabalho"; nome acessível e acionável por teclado; some, junto com o divisor,
   quando desativado no Control Center (Sistema) ou indisponível na plataforma

```text
            +----------------------------------------------------------------------+
            | [Ini][Pes][VT] [App][App][App] [Run][Run] [Lix] | [Vol][Rede] 12:30 | ▮ |
            |                    .                  .                       16/12  |   |
   wallpaper+----------------------------------------------------------------------+
                                  ^ dock.offset.bottom
                           (indicadores de execução ficam sob o ícone: .)
```

- Os aplicativos da referência visual (navegador, explorador de arquivos, mensageiros, editores) são exemplos,
  não lista fixa.
- Indicador de execução: ponto de `indicator.size` sob o ícone; representa estado real do sistema, nunca simulado
  (RF-007).
- Controles do sistema (volume, rede, idioma, bateria) são controles **próprios** do WinMcDock, não réplica da
  bandeja do Explorer; a disponibilidade varia por plataforma (RF-011, matriz em
  [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md)).
- Largura dinâmica: cresce e encolhe com a quantidade de itens (fórmula na seção 4.1).
- Iniciar, Pesquisa, Visão de Tarefas, Lixeira e a seta de ícones ocultos podem ser ocultados (config `system_items`). Hover e pressionado são
  realces discretos atrás do glifo, como na barra de tarefas; a magnificação vale para eles.
- Cores de primeiro plano (texto, glifos, pontos, divisor, realces) seguem o material realmente desenhado (tema,
  predefinição, fundo personalizado e opacidade), composto sobre qualquer papel de parede: sem desfoque, o fundo
  real fica entre "material sobre preto" e "material sobre branco", e o contraste vale para os dois extremos.
  Texto ≥ 4,5:1, glifos/pontos/divisor ≥ 3:1; a pílula do app em foco ganha contorno quando o destaque fica abaixo
  de 3:1. Quando nenhuma cor de texto alcança a meta, um fundo discreto da tinta oposta, com a menor opacidade que
  basta, entra atrás dos controles do sistema e do relógio (4,5:1) e atrás dos glifos monocromáticos (Pesquisa,
  Visão de Tarefas), divisores, indicadores e "Mostrar área de trabalho" (3:1). O botão Iniciar recebe o mesmo
  fundo, mas a meta vale para o glifo monocromático: o logotipo azul tem cor fixa e o contraste dele não é
  garantido. O valor é calculado a partir dos tokens, sem ler pixels da tela.

**Aviso de volume (HUD, RF-011).** Pílula do tamanho de uma dica, acima do item de volume, desenhada na mesma janela
da Dock (cabe na folga já reservada para dicas): símbolo de volume (mudo/baixo/médio/alto), barra de nível (largura
`hud.bar` 72 DIP, espessura 4 DIP, preenchimento no destaque) e "N%" alinhado à direita com a largura de "100%".
Aparece em toda mudança de volume ou mudo depois da primeira leitura, some ~1,4 s depois da última (timer único),
com esmaecimento de 150 ms; com redução de movimento, sem esmaecer. Esconde a dica do volume enquanto visível.
Valores preliminares.

## 4. Tokens

> **Todos os valores abaixo são preliminares e NÃO aprovados.** São o "valor de trabalho" dentro da faixa do
> briefing, para viabilizar PoCs e protótipos. Nenhum é tamanho definitivo. As dimensões definitivas da Dock
> serão fornecidas pelo mantenedor `[PRECISA ESCLARECER: dimensões definitivas da Dock (fornecidas pelo mantenedor)]`.
> Todos são **configuráveis** (RF-015) e expressos em **DIP** (pixel lógico), multiplicados pela escala do
> monitor. Nenhum valor é gravado fora do token.

### 4.1 Geometria e espaçamento

| Categoria | Token | Faixa | Valor de trabalho |
|---|---|---|---|
| Altura da Dock | `dock.height` | ícone + 2 × folga; folga da barra 2–16 DIP (pedido do mantenedor, 17/dez/2026; antes 64–72 DIP) | 68 DIP (folga 12) |
| Largura dinâmica | `dock.width` (derivada) | — | fórmula abaixo |
| Tamanho do ícone | `icon.size` | 24–64 DIP (antes 40–48; ampliada a pedido do mantenedor, 17/dez/2026) | 44 DIP |
| Escala máxima do ícone | `icon.scale.max` | 1,5–1,65x | 1,6x |
| Espaçamento entre ícones | `icon.spacing` | 2–16 DIP (antes 6–10) | 8 DIP |
| Padding do container | `dock.padding` | 10–14 DIP | 12 DIP |
| Distância da borda da tela | `dock.offset.bottom` | 0–24 DIP (antes 8–12) | 10 DIP |
| Raio do container | `dock.radius` | 20–24 DIP | 22 DIP |
| Espessura da borda | `dock.border.width` | 1 DIP | 1 DIP |
| Indicador de execução | `indicator.size` | 3–4 DIP | 4 DIP |
| Ícone de controle do sistema | `system.icon.size` | 16–20 DIP | 16 DIP (slot de 28 DIP, dentro da cápsula de controles) |

Largura dinâmica (em repouso, sem magnificação):

```text
dock.width = 2 * dock.padding
           + N_itens * icon.size
           + (N_itens - 1) * icon.spacing
           + largura(divisores)
           + largura(controles do sistema)
           + largura(relógio e data)
```

`N_itens` conta Menu Iniciar, Pesquisa, fixados e em execução. Há largura máxima ligada à área de trabalho do
monitor (a definir; ver pendências).

### 4.2 Material, borda e opacidade

| Categoria | Token | Faixa | Valor de trabalho |
|---|---|---|---|
| Intensidade de blur | `glass.blur` | — | sem valor de trabalho (a definir) |
| Opacidade do fundo | `glass.opacity` | — | sem valor de trabalho (a definir) |
| Cor/opacidade da borda | `dock.border.color` | — | derivada do tema (a definir) |
| Sombra | `dock.shadow` | suave | sem valor de trabalho (a definir) |

`[PRECISA ESCLARECER: valores iniciais de blur, opacidade, sombra e raio de influência da magnificação]`

Limite técnico: o backdrop do DWM **não expõe raio de blur** — o sistema aplica o efeito do material escolhido.
Logo, `glass.blur` só se aplica de fato ao fallback e ao tint sobre o material do sistema; a intensidade
controlável com blur real é **a validar na PoC-04** (ADR-008).

### 4.3 Magnificação, movimento e tipografia

| Categoria | Token | Faixa | Valor de trabalho |
|---|---|---|---|
| Duração das animações | `motion.duration` | 150–250 ms | 200 ms |
| Raio de influência da magnificação | `magnification.radius` | — | sem valor de trabalho (a definir) |
| Fonte do tooltip | `tooltip.font.size` | 12–13 DIP | 12 DIP |
| Distância do tooltip e da prévia | `tooltip.gap` (`TOOLTIP_GAP`) | — | 10 DIP acima do ícone ampliado (tooltip) e do topo da cápsula ou do ícone ampliado (janela da prévia); um token só, para as duas ficarem à mesma distância |
| Fonte do relógio e da data | `clock.font.size` | 11–15 DIP | 14 DIP |
| Família tipográfica | `font.family` | — | seção 11 |

Os tokens de `system.icon.size` e `indicator.size` estão em 4.1. Tokens derivados (largura da área do relógio, altura
do tooltip, etc.) nascem junto do componente e seguem a mesma regra: em DIP, configuráveis, preliminares.

## 5. Material de vidro

O material é o que torna a Dock "de vidro". Há dois mecanismos que **não são equivalentes**:

| Mecanismo | O que é | Efeito |
|---|---|---|
| Gradiente translúcido | cor semitransparente desenhada pela própria UI | o wallpaper aparece nítido por trás; sem desfoque |
| Backdrop blur real | o compositor do sistema desfoca o que está atrás da janela | o fundo fica desfocado e adapta-se ao wallpaper |

- O gradiente translúcido é o **fallback**, nunca apresentado como "vidro real".
- Camadas do material (de trás para frente): backdrop (blur real ou fallback) → tint do tema → borda de
  `dock.border.width` → sombra suave → realce discreto no topo (opcional; sem reflexo exagerado).
- Saturação e tint se adaptam ao wallpaper e ao tema onde a plataforma permitir.

| Plataforma | Mecanismo | Observação |
|---|---|---|
| Windows 11 22H2+ (build 22621+) | backdrop do DWM (`DWMWA_SYSTEMBACKDROP_TYPE`) | combinar com janela transparente do Slint é a PoC-04; sem sucesso, fallback |
| Linux KDE Plasma (Wayland) | blur do compositor (`org_kde_kwin_blur`) | Fase 7; PoC-16 |
| Linux GNOME | blur para clientes comuns a validar (PoC-17); se ausente, fallback translúcido | fallback translúcido; PoC-17 |
| Qualquer um sem suporte | gradiente translúcido consistente | visual coerente com o tema |

Detalhe técnico (APIs, builds, limites) fica em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md); a decisão é o
ADR-008 em [`DECISIONS.md`](DECISIONS.md). API não documentada nunca é caminho principal.

## 6. Estados

| Estado | Visual | Comportamento |
|---|---|---|
| Default | ícone em repouso, escala 1,0 | aguarda interação |
| Hover | magnificação progressiva; tooltip após atraso curto | feedback no próximo frame (RNF-006); sem ação |
| Pressed | leve redução de escala/brilho | confirma o clique; ação dispara no soltar |
| Focused | anel de foco visível, contraste suficiente | navegação por teclado; Enter/Espaço ativam |
| Running | indicador (`indicator.size`) sob o ícone | reflete processo/janela real |
| Active | indicador reforçado ou destaque do ícone | aplicativo com a janela em primeiro plano |
| Disabled | ícone atenuado, sem magnificação | ignora clique; tooltip diz o motivo quando houver |
| Dragging | ícone elevado seguindo o cursor; vizinhos abrem espaço | reordena fixados; persiste a ordem (RF-009) |
| Attention | destaque discreto e não repetitivo | só se existir fonte real (RF-018 é Pesquisa); nada simulado |
| Launching | animação de lançamento (bounce discreto) até a janela aparecer | tem teto de tempo; impede abertura duplicada |
| Loading | ícone provisório (fallback) ou esqueleto discreto | troca pelo ícone real sem salto de layout |
| Hidden | Dock fora da área visível (auto-hide); sobra uma faixa invisível de 2 px na borda de baixo, na largura da Dock | reaparece quando o cursor encosta na borda (RF-013); fica visível enquanto um menu, painel, prévia, arraste ou abertura de app estiver ativo |

## 7. Ícones

O RF-021 define três estilos. O processamento é da camada `icons` (ADR-015), uma vez por (aplicativo, estilo,
tamanho em pixel físico, tema), com cache.

| Estilo | Status | O que faz |
|---|---|---|
| **Native** | Deve | apresenta o ícone original do sistema ou do aplicativo, sem moldura |
| **Rounded** | Deve — **padrão proposto** | ícone dentro de geometria quadrada de cantos arredondados (squircle); preenchimento adaptativo, proporção preservada |
| **Glass** | Pesquisa | variação opcional translúcida com profundidade; depende de validação visual e técnica |

Regras de normalização:

- Detectar a área útil (margem transparente) e centralizá-la; alinhar todos ao mesmo tamanho ótico.
- **Nunca cortar nem distorcer o logotipo.** Preservar proporção, contraste, transparência e identidade.
- Preenchimento adaptativo: o fundo do squircle (Rounded/Glass) é escolhido para manter contraste; ícone que já
  é quadrado e preenche a área recebe padding mínimo.
- **Fundo do tile Rounded vem do próprio ícone** (pedido do mantenedor, 16/dez). Ícone que já preenche o quadrado
  só é recortado no squircle. Logo redondo ou irregular fica a ~80% sobre um tile liso da cor da borda externa da
  arte, com filete interno de ~1 px em repouso (10%; branco em tile escuro, preto em tile claro). Sem gradiente, para
  o disco do logo não aparecer contornado. Se o logo sumir nessa cor (logo de uma cor só), o tile vira um tom da mesma
  cor com contraste ≥ 3:1. Glifo branco, preto ou cinza recebe o neutro (`color.elevated`) que mais contrasta com ele.
  Logo multicolorido sem cor dominante (ex.: Chrome) recebe o neutro claro, ou o escuro se menos da metade dele for
  legível no claro. A cor independe do tema. Código: `desktop/src/icons/tile/mod.rs`.
- Fallback para ícone ausente: ícone genérico próprio (ativo do projeto), nunca emoji ou caractere Unicode.
- Processar no **carregamento** e guardar em cache (memória LRU e disco); invalidar quando o executável muda.
- **Nada de processamento gráfico durante animação.** A magnificação só redimensiona bitmaps prontos; reduz,
  nunca amplia além do bitmap extraído.
- Sem ícones, marcas ou ativos da Apple.

## 8. Dynamic Magnification

Inspirada na Dock da Apple (RF-006). Modelo a validar em protótipo (Fase 2):

| Aspecto | Regra |
|---|---|
| Entrada | distância horizontal `d` entre o cursor e o centro de cada ícone |
| Curva | escala cai de `icon.scale.max` (no cursor) até 1,0 no `magnification.radius`, com curva suave (ex.: cosseno/ease); sem degrau |
| Interpolação | estado-alvo muda por evento; a escala segue o alvo com transição de `motion.duration` |
| Reposicionamento | a escala dos ícones empurra os vizinhos; posições recalculadas cumulativamente — **sem sobreposição** |
| Eixo | magnificação cresce para cima, ancorada na base; a largura da Dock acomoda o ganho |
| Hit-area estável | o teste de acerto usa os slots de repouso (sem magnificação), para o alvo do clique não fugir do cursor |
| Área transparente | o espaço acima da Dock reservado à magnificação não bloqueia cliques nas janelas de trás (PoC-03) |
| Repouso | sem cursor sobre a Dock, nenhum frame é renderizado |

Proporções e raio ficam em tokens (seção 4); o algoritmo vive em `animation/` (puro, testável sem Windows).

## 9. Animações

Todas orientadas a **tempo** (não a frame), compatíveis com 60/120/144 Hz, sem loop ocioso (ADR-007).

| Animação | Observação |
|---|---|
| Dynamic Magnification | seção 8 |
| Hover transitions | duração em `motion.duration` |
| Launch bounce | discreto; com teto de tempo |
| Tooltip transitions | entrada/saída curta; atraso antes de aparecer; o nome continua visível durante a espera da prévia e só some quando a prévia daquele app aparece (sobre outro item, com a prévia ainda saindo, o nome do novo item aparece) |
| Drag and drop | abertura de espaço entre vizinhos; soltura com acomodação; arquivos sobre o ícone de um app destacam o ícone (como sobre a Lixeira) e abrem com ele ao soltar |
| Auto-hide | desliza para baixo até sair da tela em 280 ms (`ease_out_cubic`; volta parcial leva a parte proporcional), espera de 500 ms para esconder e 200 ms para mostrar (configuráveis, 0–3000 e 0–1000 ms); reversível a qualquer momento; movimento reduzido: troca instantânea (RF-013) |
| Context menu | entrada rápida e simples; menu nativo do Windows. App: janelas abertas pelo título · Abrir/Nova janela, Mostrar janela, Minimizar · Manter na Dock (ou Remover/Mover), Abrir ao iniciar (marcável), Mostrar no Explorer · Sair (e, com Shift, Forçar saída… com confirmação) · Opções da Dock… (RF-008) |
| Entrada e saída de aplicativos | crescimento/encolhimento do slot; largura anima suavemente |
| Minimizar no ícone | efeito "Escala" (`windows.minimize_effect`): a miniatura ao vivo da janela vai do retângulo dela até o ícone em 250 ms (`ease_in_out_cubic`), com fade nos últimos 20 %; ao restaurar, o caminho inverso sem fade, e a janela volta sob a miniatura, que sai 50 ms depois. Só para ações da Dock (PoC-22); movimento reduzido ou "Nenhum": troca instantânea (RF-005) |
| Transições de tema | cross-fade do tint, sem piscar |

- Fora de animação ativa, **nenhum timer de alta frequência** e nenhum redesenho contínuo.
- **Redução de movimento:** respeita a preferência do sistema; com ela ativa, transições viram troca instantânea
  ou fade curto, e a magnificação pode ser desativada.
- Todas interrompíveis: nova entrada do usuário redireciona o estado sem salto.

## 10. Temas

| Tema | Descrição |
|---|---|
| **Dark** | tint escuro sobre o material; **Dark Glass é o tema prioritário** |
| **Light** | tint claro sobre o material |
| **System** | segue a preferência claro/escuro do sistema operacional |
| **Adaptive Glass** | tint e saturação se adaptam ao wallpaper e ao tema |

### 10.1 Temas da Dock (galeria, RF-037)

Em Aparência → "Tema da Dock", acima do par Material + Tema. "Padrão" é o material escolhido no tema
claro/escuro, como antes. Os demais fixam fundo, borda, brilho e destaque e ignoram o tema claro/escuro.
Valores preliminares, em `desktop/src/presentation/tokens/themes.rs` (casa dos números). Texto e glifos
não aparecem na tabela: saem de `presentation::contrast` para o material desenhado (seção 3).

| Tema | Fundo | Preenchimento | Borda | Brilho | Destaque |
|---|---|---|---|---|---|
| **Padrão** | do tema | material escolhido (seção 5) | 1 DIP, realce no topo | — | `color.accent` |
| **Orvalho** | claro | vidro leitoso frio, `#FAFCFF` 70% → `#E2ECF8` 81% | 1 DIP branca | — | `#0068C8` |
| **Ardósia** | escuro | marinho quase opaco, `#222C42` → `#141B2B` | sem borda | — | `#5CAAFF` |
| **Lume** | escuro | grafite `#1A1B20` → `#0F1014` | 1,5 DIP ciano `#40E0D0` → `#38AAF8` | — | `#40E0D0` |
| **Âmbar** | claro | laranja `#FF923A` → `#F67022` | 2 DIP branca | — | `#6E2400` |
| **Linho** | claro | creme `#F8F2E6` → `#ECE2D0` | 1 DIP, base morna | — | `#96581C` |
| **Névoa** | escuro | fumaça `#282A30` 70% → `#1E2026` 75%, sem ladrilhos | 1 DIP tênue | — | `color.accent` |
| **Crepúsculo** (Especial) | escuro | violeta `#381260` → magenta `#8C1A54`, na horizontal | 1,5 DIP rosa `#FF54B0` → laranja `#FF9C40` | rosa | `#FF80C4` |
| **Solstício** (Especial) | escuro | azul de noite `#121E40` → `#080D20` | 1,5 DIP dourada `#F6D278` → `#C49234` | dourado | `#F6CA68` |

"Personalizar este tema" ajusta por cima de qualquer tema: cor de destaque (o brilho segue a cor
escolhida), cor do fundo, opacidade, borda (liga/desliga), brilho (liga/desliga), formato e raio dos
cantos e indicador de app aberto. "Restaurar" volta tudo ao padrão e mantém o tema. Os ajustes são
globais, não por tema. O cartão da galeria é desenhado pelo pintor da Dock (mesmo halo, preenchimento e
borda) sobre um papel de parede próprio de cada tema, sem os ajustes.

- A troca de tema atualiza tint, borda, brilho e texto; não muda geometria.
- Temas só diferem em cor/opacidade/material, nunca em dimensão (as dimensões vêm dos tokens). Única
  exceção: a espessura da borda, de 1 a 2 DIP.
- Opacos mantêm as duas paradas do preenchimento do mesmo lado da faixa de luminância (≤ 0,15 ou
  ≥ 0,22), para o relógio ler sem pílula de reforço.
- Brilho = a sombra desenhada centrada, na cor do brilho, dentro dos 5 DIP de `shadow_extent` (pixel
  com alfa captura clique), em quatro camadas e sem desfoque.
- Alto contraste do sistema sobrepõe o tema, inclusive gradiente, borda colorida e brilho (seção 12).

## 11. Tipografia

| Plataforma | Fonte | Observação |
|---|---|---|
| Windows 11 | Segoe UI Variable | fonte do sistema |
| Windows (fallback) | Segoe UI | quando a Variable não existe |
| Linux | fonte do sistema; fallback Cantarell / Noto | **a validar** na Fase 7 |

- **Nunca** San Francisco: não depender de nem redistribuir fonte proprietária da Apple.
- Tooltip e relógio usam `tooltip.font.size` e `clock.font.size`; a escala de texto do sistema é respeitada.
- Formato de data e hora segue as configurações regionais do sistema (RF-010).

## 12. Acessibilidade

| Tema | Regra |
|---|---|
| Contraste | texto e ícones de controle com contraste suficiente sobre qualquer wallpaper, no material de vidro e no fallback (meta: AA; verificar em wallpapers claros e escuros) |
| Teclado | toda ação alcançável sem mouse; ordem de foco segue a anatomia (seção 3). Dock: atalho global (padrão Win+Shift+D) abre o modo de foco; ←/→ Home/End andam, Enter/Espaço ativam, Shift+F10/Menu abrem o menu, Esc sai (RF-036, ADR-022) |
| Foco | anel de foco sempre visível, nunca removido. Na Dock: tokens `focus_ring_width`/`focus_ring_gap` e cor `focus.ring` (o accent; quando ele fica abaixo de 3:1 sobre o material, o mesmo contorno de contraste da pílula do app em foco, `accent_outline`), só no modo de teclado, nunca por uso do mouse; sem transição, então a redução de movimento vale por construção |
| Áreas de toque | alvo mínimo confortável também para toque; hit-area estável (seção 8) |
| Escala | respeitar escala de texto e DPI do sistema (100–300%) |
| Alto contraste | modo do sistema sobrepõe tema e material: cores do sistema, sem transparência. Na Dock: cápsula `COLOR_WINDOW`, texto, glifos, bordas e divisórias `COLOR_WINDOWTEXT`, anel de foco e destaque `COLOR_HIGHLIGHT`, sem sombra nem véus (ADR-022) |
| Redução de movimento | seção 9 |
| Leitores de tela | nome acessível por item, estado (executando, ativo) anunciado. Dock: provedor UI Automation próprio (ADR-022); Control Center: AccessKit do Slint; Linux: AT-SPI — **a validar** |

## 13. Identidade da marca

Símbolo aprovado: pixel art de uma Dock com três ícones, o central ampliado, com raios acima e base em bandeja.
Pixel art só na marca; a interface é contemporânea e minimalista. Arquivos-fonte em
[`assets/references/identidade/`](../assets/references/identidade/) (16/dez/2026):

| Arquivo | Conteúdo | Uso |
|---|---|---|
| `Ícone Pixelado de Janela Azul Brilhante-1.png` | símbolo aprovado, fundo preto com brilho, 1536×1024 | **ícone oficial**: `.exe`, bandeja, Control Center, Sobre, instalador futuro e topo do `README.md` (escolha do mantenedor, 17/dez/2026) |
| `Logótipo Pixel WinMcDock-2.png` | logotipo **vertical**: símbolo + palavra, fundo escuro | Releases e instalador futuro (tema escuro). "WinMc" em tom escuro quase some no fundo escuro: precisa de variante clara antes do uso |
| `Logótipo Pixel WinMcDock-3.png` | logotipo **horizontal**: palavra "WinMc" grafite + "Dock" azul, fundo claro | só a palavra (tema claro). O símbolo deste arquivo é **outro** (grade 2×2) → pendência abaixo |

Regras de aplicação:

- Os arquivos são raster gerados, sem fundo transparente nem grade de pixel exata. Para `.ico` (16, 20, 24, 32,
  48, 256 px) e bandeja, redesenha-se o símbolo **na grade de pixel**, fiel à geometria do arquivo `-1`, com fundo
  transparente e sem o brilho. O brilho fica só em material de divulgação.
- Em 16–20 px (bandeja), versão simplificada: três ladrilhos e base, sem os raios se ficarem ilegíveis. Uma
  variante para barra clara e outra para barra escura.
- Cores do símbolo: Brand Blue `#0088F5` (ladrilho central e raios), Silver `#D8DFE7` (laterais), Graphite
  `#20242A` (contorno).
- Os derivados ficam em `desktop/assets/brand/` com origem registrada. O arquivo-fonte não é alterado.

## 14. Paleta e tokens semânticos

Valores iniciais do mantenedor (16/dez/2026), centralizados como tokens semânticos, nunca hex no componente.

| Token | Dark | Light |
|---|---|---|
| `color.brand` | `#0088F5` | `#0088F5` |
| `color.accent` (texto/ícone ativo) | `#0088F5` | `#0068C8` proposto: `#0088F5` dá só 3,6:1 sobre branco |
| `color.bg` | `#181818` | `#FFFFFF` |
| `color.surface` | `#242424` | `#F5F5F5` |
| `color.elevated` | `#333333` | `#EBEBEB` |
| `color.text.primary` | `#F5F5F5` | `#191919` |
| `color.text.secondary` | `#A8A8A8` proposto (5,3:1 sobre `elevated`) | `#595959` proposto (5,9:1) |
| `color.graphite` · `color.silver` | `#20242A` · `#D8DFE7` | idem |

- O azul aparece só em estado ativo, toggle, slider, foco e ação primária. Sem excesso de cor, gradiente, neon ou
  sombra pesada. Exceção: na Dock, os temas da seção 10.1 (gradiente e brilho dos Especiais), escolhidos pelo usuário.
- O vidro elaborado fica na Dock. O Control Center usa superfícies neutras opacas.

## 15. Control Center e componentes

A janela é um software desktop premium, não um painel administrativo. Conteúdo e organização vêm dos wireframes de
`assets/references/control-center/`; medida e estilo vêm daqui.

| Token (preliminar) | Valor |
|---|---|
| Janela inicial | ~820 × 600 DIP (mínimo 640 × 480) |
| Sidebar | ~200 DIP (implementado: 212 DIP e item de 32 DIP, para caber "Em breve" e as 12 páginas em 600 DIP; preliminar, aguarda aprovação do mantenedor) |
| Texto padrão · secundário · título | 14 · 12 · 18–22 DIP |
| Ícones de navegação | 16–18 DIP |
| Raio dos grupos | 12–16 DIP |
| Espaçamento | escala 4 · 8 · 12 · 16 · 24 DIP |
| Transições de interface | 120–200 ms |

Comportamento:

- Alteração aplicada na hora e persistida automaticamente.
- Pesquisa de configurações e prévia ao vivo da Dock (desenhada pelo painter real; refeita também quando chegam ícones novos, ex.: troca de estilo).
- Temas claro, escuro e sistema.
- Restaurar padrões.
- Janela criada sob demanda: ao fechar, libera os recursos gráficos e a Dock continua.
- Navegação completa por teclado.
- Páginas (sidebar): **Dock** — Itens da Dock, Aparência, Layout, Ícones, Animações; **Sistema** — Geral, Sistema, Janelas, Multimídia, Monitores, Desempenho; **Sobre** — Sobre e atualizações (* = "Em breve"). Itens da Dock lista os apps fixados na ordem da Dock, com mover para cima/baixo e remover (botões de ícone com nome acessível), e "Adicionar à Dock": lista local dos apps instalados, com pesquisa por nome; app já fixado aparece como "Na Dock"; app empacotado mostra "App da Microsoft Store ou do Windows" no lugar do AppUserModelID. Multimídia tem o grupo "Ilha" (RF-033) e linhas só de leitura que dizem onde ficam os controles de mídia (Ilha e prévia da janela do player) e a troca da saída de som (volume da Dock); vários players e estado do microfone na Dock ficam fora da página enquanto não existem.
- Layout e Animações: tamanho dos ícones, altura da barra (ícone + 2 × folga de 2–16 DIP, via `layout.dock_height`; a folga é o que fica guardado, então a barra acompanha o ícone), espaçamento e margem inferior (ícone 24–64, espaçamento 2–16, margem 0–24 DIP; as faixas ficam em `Layout::*` de `config/schema/layout.rs`), "Movimento" (cartões Nenhum / Crescer / Lente: Crescer amplia só o ícone sob o cursor sem mover os vizinhos; Lente é a magnificação com vizinhos), escala máxima (desabilitada em Nenhum), "Ao abrir um app" (Nenhuma / Pulo / Pulso / Tremor: repete enquanto o app abre e para, no fim do ciclo, quando surge uma janela nova do app ou após 8 s; movimento reduzido desliga) e reduzir movimento valem na hora na Dock. A borda é só a inferior (sem linha própria na página; o monitor fica na página Monitores). Com a barra principal ligada, a margem também define a faixa reservada. A animação ao abrir vale para app aberto pela Dock e cresce com o tamanho do ícone.
- Monitores: lista os monitores conectados (nome do Windows quando há, resolução, escala, principal) e "Mostrar a Dock em" (`monitors.target`): todos os monitores (padrão; uma cópia da Dock em cada monitor além do principal, com os mesmos itens, relógio e controles, hover e magnificação próprios, clique, menu e roda de volume iguais aos da principal), o monitor principal ou um monitor da lista. Aplicado na hora e segue `WM_DISPLAYCHANGE`; monitor escolhido desconectado volta ao principal sem perder a escolha. Com a barra principal ligada, a Dock principal fica no principal (aviso na página e o motivo em cada monitor bloqueado; "Todos os monitores" continua disponível); cada cópia reserva a sua própria faixa como AppBar no seu monitor, e janelas maximizadas param acima dela em todos. Seguir o cursor ficou de fora (exigiria polling ou hook global).
- Desempenho: números do próprio processo (memória em uso e privada, CPU dos últimos 3 s em relação ao computador todo, "Medindo…" até a segunda amostra, linhas de execução e identificadores), lidos a cada 1 s só enquanto a página está visível; sem timer fora dela (ADR-007). "Modo economia" só combina ajustes que já existem (magnificação desligada + reduzir movimento ligado).
- Janelas (`config.windows`): clique no app aberto minimiza (como a barra do Windows; desligado, só traz para a frente), apps abertos não fixados com separador opcional antes deles (desligado por padrão), indicador ponto/linha/desligado, prévia das janelas ao passar o mouse com tempo Rápida 250 / Normal 400 / Calma 700 ms (valor fora dos três aparece como Normal; RF-019; desabilitada enquanto a capacidade "Miniaturas de janelas" estiver indisponível), "Roda sobre um app" (padrão ligado: a roda sobre um app com várias janelas traz a próxima/anterior para a frente; desligado, nada), grupo "No fim da Dock" (apps abertos não fixados com separador e a engrenagem que abre o Control Center, `system_items.settings`, padrão ligada). Grupo "Minimizar": "Efeito ao minimizar" Nenhum/Escala (padrão Escala) e "Janelas minimizadas na Dock" (padrão desligado; cada janela minimizada vira um item antes da Lixeira, depois de um divisor, com a miniatura ao vivo a 8 % da borda do slot sobre o ícone do app, que fica como reserva; o clique restaura). Lixeira e Visão de Tarefas ficam só em Itens da Dock.
- O motivo de cada recurso limitado ou indisponível (página Sistema) aparece traduzido; o texto técnico em inglês fica só no log.
- Idioma "Sistema" segue o idioma de exibição do Windows (en se for inglês; senão pt-BR) e volta a ele ao vivo.
- Geral: "Iniciar com o sistema" grava o valor `Run` do usuário (sem administrador); botões abrem a pasta de configurações e a pasta de registros no Explorer. "Restaurar padrões" pede confirmação e só desliga o início com o Windows se o usuário ligar "Também desligar…" antes (linha visível só com o início ligado); os apps fixados ficam.
- Sobre e atualizações (ADR-019, RF-034): "Verificar atualizações" consulta o GitHub numa thread de trabalho e mostra o estado (verificando, na versão mais recente, "Nenhuma versão publicada ainda" para resposta 404, nova versão disponível ou erro em pt-BR). Com versão nova: "Ver novidades" (página da versão no navegador) e "Atualizar e reiniciar" (baixa, confere o SHA-256, troca o exe e reinicia). Pasta sem gravação esconde o botão e indica o download manual. "Verificar ao abrir" vem desligado. Links para o repositório e para as issues abrem no navegador padrão (Shell).
- Página sem implementação aparece como prévia honesta: linhas só de leitura com etiqueta "Planejado" e fonte no PRD ou no backlog, sem controle falso. Na sidebar, ela leva a etiqueta "Em breve".
- Rótulos pt-BR dos nomes de design: os presets Modern Glass, Classic Frosted, Minimal e Solid aparecem como "Vidro moderno", "Vidro fosco", "Mínimo" e "Sólido"; os estilos Native e Rounded, como "Original" e "Arredondado". O nome em inglês fica neste documento, no `config.json` e na interface em inglês.
- Cada linha de ajuste tem ícone (Segoe Fluent Icons), título, descrição de uma linha que explica o efeito e o controle à direita. Escolhas curtas usam `SegmentedControl`; opções visuais (tema, estilo de ícone) usam cartões selecionáveis (`OptionCard`, papel de rádio).

Componentes, no método do Astryx: primitivas (Button, IconButton, Toggle, Checkbox, Radio, Slider, Select,
SearchField, Tooltip) e compostos (SegmentedControl, SettingsGroup, SettingsRow, SidebarItem, ContextMenu,
Popover, ColorPicker, Dialog, DockPreview, ThemeSelector). Cada um consome só tokens e cobre os estados da seção 6
(repouso, hover, pressionado, foco, desabilitado, marcado). Sem abstração ou dependência além do necessário.

## 16. Nunca faça

- Copiar a interface do macOS, usar ícones, marcas ou ativos da Apple, ou fonte San Francisco.
- Criar uma segunda barra flutuante para bandeja ou controles do sistema.
- Usar emoji, caractere Unicode ou ícone genérico como representação definitiva de um aplicativo.
- Cortar, distorcer ou recolorir o logotipo de um aplicativo.
- Escrever dimensão, cor ou duração literal no componente; todo valor sai de token.
- Levar a estética pixel art da marca para a interface; ela fica no símbolo e no logotipo.
- Usar gradiente, neon ou o azul da marca como decoração; o azul marca estado ativo, foco e ação primária.
  Exceção funcional: a marca 2x2 azul do item Iniciar representa o próprio botão Iniciar do sistema; não é ativo de
  marca do projeto e nunca é usada fora desse botão.
- Tratar valor de trabalho como definitivo antes do aval do mantenedor.
- Apresentar gradiente translúcido como "backdrop blur real".
- Depender de API não documentada do sistema para o material de vidro.
- Reprocessar ícone durante animação.
- Manter renderização contínua ou timer de alta frequência sem animação ativa.
- Simular estado de execução, badge ou notificação.
- Efeito pesado: sombra marcante, reflexo exagerado, brilho que atrapalhe o minimalismo. Exceção: o brilho dos temas
  Especiais (seção 10.1) e o brilho que o usuário liga em "Personalizar este tema", sempre dentro de 5 DIP.
- Usar classe de cor ou sombra fora do conjunto de tokens.

## 17. Ilha

Pílula de mídia no topo (RF-033), numa janela em camada própria. Usa sempre um material escuro próprio, qualquer
que seja o tema da Dock (referência do mantenedor, 16/dez/2026). Valores em DIP, preliminares, centralizados em
`IslandMetrics` (`M`) e `IslandPalette` (`P`) de `presentation/island_painter.rs`.

| Parte | Recolhida (pílula) | Expandida (cartão) |
|---|---|---|
| Caixa | 220 × 30, cápsula, a 6 do topo da área de trabalho | 340 × 164, raio 16, sem borda, pendurada do mesmo topo |
| Capa | 22 × 22, raio 6 | 56 × 56, raio 10, recorte central |
| Texto | título 12, uma linha com reticências | "♪ App" 12 em `accent`; título 15 em negrito (Segoe UI Bold); artista 13 em `secondary` |
| Extra | glifo de nível de 5 barras (3 a 15 de altura) | glifo de nível à direita da linha do app; progresso: tempo decorrido, trilho 4 (`track`) com preenchimento branco (`fill`), duração; botões circulares 34 / 42 / 34 (`button`, `button_hover`, `button_pressed`) |

- Cores (`P`): material `#0E0E0EFC`, sombra suave sem desfoque (3 anéis de `#0000001C`), texto `#F5F5F5`,
  secundário `#A0A0A0`, acento quente `#FFB040` (tocando; pausado usa o secundário).
- Barras de nível: animadas a ~15 fps só com mídia tocando, Ilha visível e movimento permitido; altura por barra =
  pico do dispositivo de saída (raiz quadrada) × oscilação com fase própria, com subida rápida e descida lenta;
  sem medidor, oscilação sintética suave. Fora disso, estáticas.
- Tempos: hover 250 ms para abrir, saída 600 ms para fechar, transição 200 ms com `ease_out_cubic`; instantânea com
  redução de movimento. Progresso atualiza a 2 Hz só com o cartão aberto e tocando.
- Glifos de transporte e nota são vetoriais; sem capa, um bloco `placeholder` com nota.
- Fora da forma visível, alpha 0: o clique passa. A Ilha nunca ativa a janela nem rouba o foco.
- Avisos (PoC-11, `island.show_notifications`): aviso novo entra como linha própria (22 de altura) acima da linha
  de mídia por ~3 s, ponto `accent` + "App · título"; a pílula cresce para baixo e volta (instantâneo com redução de
  movimento). Rajada vira o mais recente + "+N". Sem mídia, o aviso ocupa a pílula inteira.
- Parte de avisos do cartão: chip 32 de altura (fundo `chip` `#FFB04024`, ponto âmbar, texto `chip_text` `#FFC470`)
  com botão de abrir o app (32 × 32, só com AUMID conhecido); rodapé 28 com sino, "Avisos recentes · N" e botão
  "Ver" 44 × 26 (abre a central de notificações). Espaço de 8 entre chip e rodapé.
- Microfone (`island.show_mic`): ao começar o uso, a linha transitória mostra ponto `mic` `#FF5C48` + "App · gravando"
  por ~4 s; depois, só um ponto de raio 3,5 na borda esquerda da pílula, com a linha de mídia deslocada 12 à direita.
  Passar o ponteiro mostra a linha de novo; o cartão ganha uma linha de 22 no fim com o mesmo texto. Sem pulso.
- Pílula vazia: com `island.always_show`, a cápsula fica à mostra mesmo sem mídia nem aviso; em tela cheia a Ilha
  some e nada anima.

## 18. Painéis da bandeja

Painéis de volume, rede e idioma (RF-011, ADR-021), abertos pelo clique no segmento da pílula. Popup em camada
próprio, desenhado na CPU como a Ilha. Valores em DIP, preliminares, em `PanelMetrics` (`M`) e `PanelPalette` de
`presentation/tray_panel_painter.rs`.

- Caixa: largura 320, raio 12, borda de 1 px, sombra de 3 anéis sem desfoque; centrada acima do segmento, a 10 da
  cápsula, presa à área de trabalho na horizontal e nunca acima do topo dela.
- Material: o do tema da Dock, opaco como a dica (escuro `#242428FA`, claro `#FAFAFAFC`), com o destaque da Dock.
  Texto `#F5F5F5`/`#191919`, secundário `#A8A8A8`/`#595959`.
- Linhas (recuo 6, realce de hover/pressionado com raio 6): volume 52 (botão de mudo 32, trilho 4 com preenchimento
  no destaque, botão 16, "N" à direita); interruptor 44 (rótulo, "Ligado/Desligado", interruptor 40 × 20 como o do
  Windows); escolha 40, ou 50 com segunda linha (marca de seleção no destaque); título de seção 30; aviso 44; link 36.
  Coluna de ícones 44, glifos Segoe Fluent 16; texto 13, secundário 11,5, com reticências.
- Divisor de 1 px antes do primeiro link. Ordem: conteúdo (volume e saídas; Wi-Fi, redes até 6, cabo, Bluetooth;
  idiomas), depois links (Mixer de volume, Configurações de som; Mais redes Wi-Fi, Dispositivos Bluetooth, Rede e
  Internet; Configurações de idioma).
- Rede: barras de sinal em 4 níveis com as que faltam esmaecidas; rede conectada no destaque com "Conectado";
  cadeado nas redes protegidas. Sem Wi-Fi e com conexão: "Conectado por cabo".
- Sem animação de entrada: aparece já pronto, depois que os dados chegam. Teclado: Esc fecha, setas movem o realce,
  Enter/Espaço acionam, esquerda/direita ajustam o volume.
- Fecha com clique fora do segmento próprio em qualquer Dock (principal ou cópia), troca de janela em primeiro
  plano, Esc ou novo clique no segmento, mesmo se o Windows recusar o primeiro plano ao painel. O item "Dispositivos
  de saída" do menu de contexto abre o painel de volume. Com o painel aberto, o HUD de volume da Dock não aparece.

## Decisões visuais pendentes

| Pendência | Origem |
|---|---|
| `[PRECISA ESCLARECER: dimensões definitivas da Dock (fornecidas pelo mantenedor)]` | seção 4; todos os valores são preliminares |
| `[PRECISA ESCLARECER: valores iniciais de blur, opacidade, sombra e raio de influência da magnificação]` | seção 4.2/4.3 |
| `[PRECISA ESCLARECER: raio da Dock: cápsula (metade da altura), como nas referências de assets/, ou 20–24 DIP do briefing?]` | seção 2.1, token `dock.radius` |
| Backdrop do DWM sobre janela transparente do Slint e controle de intensidade | PoC-04, ADR-008 |
| Estilo Glass: viabilidade visual e técnica | RF-021 (Pesquisa), PoC-05, ADR-015 |
| Fonte no Linux e leitores de tela via UI Automation/AT-SPI | a validar |
| Largura máxima da Dock em relação à área de trabalho | a definir com o mantenedor |
| `[PRECISA ESCLARECER: o arquivo Logótipo Pixel WinMcDock-3.png usa uma grade 2×2 de ladrilhos, e não o símbolo aprovado de três ícones; a grade lembra o logotipo do Windows. Ele substitui o símbolo ou foi só um estudo?]` | seção 13 |
| `[PRECISA ESCLARECER: no tema claro, usar #0068C8 como accent de texto e foco, para atingir contraste AA, mantendo #0088F5 só como cor de marca?]` | seção 14 |
