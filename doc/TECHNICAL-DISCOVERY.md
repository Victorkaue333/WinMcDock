# WinMcDock — Technical Discovery (Fase 0.1)

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê

Pesquisa de leitura sobre o Windhawk e mods relacionados, para informar uma Dock nativa em Rust (MIT), **sem injeção de DLL e sem hooks em processos de terceiros**. Nenhum código foi copiado: as fórmulas abaixo foram **reescritas em pseudocódigo próprio** a partir da leitura; a implementação deve ser independente.

Regra de licença: onde a licença é GPL ou **não verificada**, vale "não copiar código; só ideias/algoritmo descrito por nós". Constantes numéricas citadas são parâmetros de ajuste (ideias), não código.

Limite desta pesquisa: ≤ 15 consultas web; leitura feita por resumo de página (arquivos grandes foram truncados). Itens sem verificação estão marcados **não verificado**.

## 1. Windhawk (projeto)

- URL: https://github.com/ramensoftware/windhawk · **Licença: GPL-3.0** (README) → não copiar código.
- Versão/SHA do commit: **não verificado** (a página não os expôs).
- Técnica: injeção global (engine `windhawk.exe` + `windhawk.dll` 32/64 bits; `windhawk-core` em Rust) que carrega cada mod, um único `.wh.cpp` compilado, nos processos-alvo; o mod usa `Wh_SetFunctionHook` para interceptar funções (ARCHITECTURE.md; detalhes internos da engine **não verificados**).
- Reaproveitável como ideia: nada da injeção (é exatamente o que NÃO faremos). Útil apenas como catálogo de comportamentos desejados.
- Limitação para nós: todo o modelo depende de código dentro de `explorer.exe`/apps de terceiros, fora do requisito do projeto.
- Os mods ficam em https://github.com/ramensoftware/windhawk-mods (`mods/*.wh.cpp`). Licença do repositório: sem `LICENSE` na raiz (404); **a licença é por mod**, no cabeçalho `@license` ou no readme. HEAD do repo consultado: `ef9b60c1d6fce206c14905657af10ad521763b5a` (2026-12-16).

## 2. Mods analisados

| Mod | Arquivo / versão | Autor | Licença | Injeta? |
|---|---|---|---|---|
| Taskbar Dock Animation | `mods/taskbar-dock-animation.wh.cpp` v1.9.3, último commit do arquivo `b5bf7afcf81ea5092437eb1a369840e068b3b6bf` (2026-12-15) | Ph0en1x-dev | **não declarada no cabeçalho (não verificado)** → tratar como "não copiar" | Sim, `explorer.exe` |
| MacOS Minimize Animation | `mods/macos-minimize-animation.wh.cpp` v3.3.0 (SHA do arquivo não coletado) | Abdullah Masood | MIT (cabeçalho) | Sim, `@include *` |
| MacOS Style Dock | `mods/macos-style-dock.wh.cpp` v1.2.7 (SHA não coletado) | Zach Vaughn | **GPL-3.0** → não copiar código | Sim, explorer + hosts do shell |
| Invisible Window Borders | `mods/invisible-borders.wh.cpp` v1.0.0 (SHA não coletado) | Bo0ii | MIT (só no readme; cabeçalho sem `@license`) | Sim, `@include *` |
| Taskbar Fluent Media Player | `mods/taskbar-fluent-media-player.wh.cpp` v1.7.1 (SHA não coletado) | Salyts | MIT (cabeçalho) | Sim, `explorer.exe` |
| Island Media Controls | **não verificado** (só listagem em windhawk.net/mods) | — | não verificado | provavelmente `explorer.exe` (não verificado) |
| Windows 11 Taskbar / Start Menu / Notification Center Styler | **não verificados nesta rodada** (não lidos) | ramensoftware (autoria não confirmada) | não verificado | Sim por natureza (estilo via XAML do shell, via `explorer.exe`/hosts; **não verificado**) |

URLs: https://windhawk.net/mods/macos-minimize-animation · https://windhawk.net/mods/macos-style-dock · https://windhawk.net/mods/invisible-borders · https://windhawk.net/mods/taskbar-fluent-media-player · demais em https://windhawk.net/mods

## 3. Prioridade 1 — Magnificação dinâmica (Dynamic Magnification)

### 3.1 O que o Taskbar Dock Animation faz (descrito por nós)

- Entrada: posição do ponteiro `p` e centro `c_i` de cada ícone ao longo do eixo da barra. Distância `d_i = |p - c_i|`.
- Raio de influência `R` (padrão ~100 px) e escala máxima `M` (padrão ~1,30; faixa 1,01 a 2,20).
- Falloff com `t = d/R` (0 fora do raio → escala 1): cosseno `f = (cos(pi*t)+1)/2` (padrão), linear `f = 1 - t`, ou cúbico `f = (1-t)^3`. Escala alvo `s_i = 1 + (M-1)*f`.
- **Intensidade global** (0..1) sobe/desce linearmente em ~150 ms quando o ponteiro entra/sai; escala alvo efetiva `1 + (s_i-1)*intensidade`.
- **Easing:** lerp exponencial independente de frame rate: `alpha = 1 - exp(-k*dt)` (k limitado a 0..60); `estado += (alvo - estado)*alpha`.
- **Vizinhos:** cada ícone ganha largura extra `e_i = (s_i-1)*L_i*spacing` (spacing padrão 0,5). Deslocamento do ícone i = (soma dos `e_j` de j<i) + `e_i/2` - `(soma total de e)/2`: a expansão cresce simétrica em torno da região do ponteiro e o conjunto fica centrado.
- **Sem sobreposição:** duas passadas (frente e trás) que empurram ícones para dentro dos limites do quadro (início do quadro, fim dos botões/início da bandeja), propagando o empurrão aos vizinhos e absorvendo parte dele nos vãos. É clamp de borda com propagação, não solver de colisão.
- Extra "bounce/respiração" quando o ponteiro fica parado >500 ms: só no ícone mais próximo (dentro de R/2), período 1200 ms, onda `sin(pi*fase)`, escala +5% e translação ~4 px.
- Técnica: injeção em `explorer.exe`; hooks por símbolo em `Taskbar.View.dll` (`TaskbarFrame::OnPointerMoved/OnPointerExited`), `Rendering` do XAML como loop, transforms de composição nos botões. **Nada disso é reaproveitável**; só o algoritmo.

### 3.2 O que o MacOS Style Dock acrescenta (GPL; só ideias)

Parâmetros de dimensionamento observados (o código do falloff estava fora do trecho lido, **não verificado**):
- tamanho do ícone `round(44 * 2^((tam-60)/50))` com tam 0..100 (≈19 a 77 px);
- escala máxima `1 + magnificacao/100` (até 2x); raio `icone*(1 + alcance/20)`;
- altura da dock `icone + 2*padY`; raio de canto `0,3*altura`; folga inferior `icone/7`; sala de bounce 0,25*icone; altura do bounce de abertura 0,4*icone.

### 3.3 Algoritmo recomendado (pseudocódigo próprio)

```
// entradas por frame: x_mouse (eixo da dock), dt, lista de itens com largura_base b_i e centro_base c_i
// parâmetros: R = 2.2 * b_medio (alvo ~110 px), M = 1.7, spacing = 1.0, k = 24, T_foco = 120 ms
intensidade += (mouse_dentro ? +dt : -dt) / T_foco ; limitar a [0,1]
para cada item i:
    t = min(|x_mouse - c_i| / R, 1)
    f = (cos(pi * t) + 1) / 2                       // falloff suave, derivada 0 nas pontas
    alvo_i = 1 + (M - 1) * f * intensidade
    s_i   += (alvo_i - s_i) * (1 - exp(-k * dt))    // easing independente de FPS
// layout: posição por soma acumulada (sem sobreposição por construção)
w_i = b_i * s_i                                      // largura efetiva
x_0 = ancora_esquerda_ou_centro - (soma w_i)/2       // dock permanece centralizada
x_i = x_{i-1} + w_{i-1} + gap
// desenhar ícone i com escala s_i, ancorado na borda da tela (cresce "para cima")
// teto: se soma w_i > largura_disponivel -> reduzir M proporcionalmente (ou escala base)
```

Diferença deliberada do Taskbar Dock Animation: como a Dock é nossa janela, o layout é soma acumulada das larguras escaladas (sem fase de "clamp/empurrão"), então não há sobreposição; o teto de largura troca o clamp.

Limitações: sem teste de feeling (parâmetros são ponto de partida); ícones raster precisam de fontes em alta resolução para não borrar em 1,7x; DPI por monitor muda `R` e `b_i`.

## 4. Prioridade 2 — Genie / minimizar

### 4.1 Como o MacOS Minimize Animation faz (MIT; ainda assim, só ideias)

- Captura a janela em um DIB 32 bpp pré-multiplicado e a esconde com `DwmSetWindowAttribute(DWMWA_CLOAK)`; desliga transições do sistema com `DWMWA_TRANSITIONS_FORCEDISABLED` durante o efeito.
- Mostra uma janela "fantasma" em camadas (`UpdateLayeredWindow`) redesenhada a cada frame; **não usa DWM thumbnails**. Motor "moderno": malha de tiles em Direct2D deformada por uma curva; motor "clássico": GDI por scanline com largura/centro interpolados.
- Hooks (`@include *`): `DefWindowProcW`, `DestroyWindow`, `ShowWindow`, `ShowWindowAsync`, `SetWindowPlacement`, `CloseWindow`, `SetWindowPos` (interceptar minimize/restore/close; DLL de origem **não verificada**).
- Destino do efeito: UI Automation em `Shell_TrayWnd`/`Shell_SecondaryTrayWnd` (botão cujo nome/processo casa com a janela) ou, se existir, uma Dock própria identificada por propriedades de janela. Detalhe curioso e relevante: o mod já prevê uma "WinMac Dock" externa e lê dela borda, centro, tamanho de ícone e posição do item (protocolo exato **não verificado**; vale confirmar se é este projeto ou homônimo antes de qualquer contrato).
- Matemática (nossa reescrita): progresso `p` em 0..1 com `e = p*p*(3-2p)` (smoothstep); fase 1 (p<0,3) o fundo da janela se estreita em direção ao ícone, fase 2 (p>=0,3) a "lâmpada" se recolhe; deslocamento horizontal por linha proporcional a `(x_icone - x_janela)` e uma onda senoidal pequena (1/7 do desvio) para o efeito de "sopro". Variante clássica: por linha `m = clamp(1,65*t - 0,65*(1-v), 0, 1)`, largura interpola de W a um "pescoço", centro interpola ao x do dock.

### 4.2 Por que não serve ao nosso modelo

Para minimizar de **terceiros** o mod precisa interceptar `ShowWindow`/`SetWindowPos`/`DefWindowProc` dentro do processo de cada app (`@include *`) e ocultar a janela real por cloak. Isso é injeção de DLL + hooks invasivos, contrário aos requisitos do projeto. Sem interceptar, o Windows já executa a animação nativa e a janela some antes de podermos animá-la.

### 4.3 Alternativas seguras

1. **Fora da v0.1.0 (decisão).** Genie de janelas de terceiros fica de fora.
2. **PoC separada A (segura):** animar só a própria Dock (bounce de abertura, ícone "sugado", pulo de notificação) — escopo 100% nosso.
3. **PoC separada B:** quando o **usuário** minimiza via clique no ícone da Dock (ação nossa, não hook), usar `DwmRegisterThumbnail` da janela alvo numa janela própria de overlay, animar o thumbnail (transformação afim por tiles, ou Direct2D/DirectComposition) e então chamar `ShowWindow(SW_MINIMIZE)`/`CloseWindow`. Limitações: o thumbnail DWM tem só transformação retangular de origem→destino (não malha arbitrária; uma malha exige `PrintWindow`/Windows.Graphics.Capture como textura, ver ressalva); o Windows ainda dispara a animação nativa no minimize (pode ser mitigado, não removido, sem hook — **não verificado se `DWMWA_TRANSITIONS_FORCEDISABLED` aplicado de fora é aceito por janela alheia**). Minimizar por outros meios (botão da janela, Win+↓) não passa pela Dock: sem efeito.
4. Captura para malha: Windows.Graphics.Capture (API pública, mostra indicador de captura) ou `PrintWindow(PW_RENDERFULLCONTENT)`; custo/UX **não verificados**.

## 5. Prioridade 3 — Material visual (blur/acrylic)

- **Mods:** Invisible Window Borders usa `DwmSetWindowAttribute(DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE)` (Win11, documentado) e hooks em `DefWindowProc` para reaplicar na ativação; limitação: hooks em todos os processos (não faremos), `DWMWA_COLOR_NONE` só no Win11. O MacOS Style Dock usa Direct2D/D3D11/DXGI para um efeito "Liquid Glass" (código não visto, **não verificado**) e estiliza o shell via XAML (não aplicável).
- **APIs próprias para nossa janela (para decidir na v0.1.0; verificar na doc da Microsoft antes de usar):**
  - `DwmSetWindowAttribute` com `DWMWA_SYSTEMBACKDROP_TYPE` (Mica/Acrylic/Tabbed; Win11 22H2+), `DWMWA_WINDOW_CORNER_PREFERENCE`, `DWMWA_BORDER_COLOR`, `DWMWA_USE_IMMERSIVE_DARK_MODE`: documentadas.
  - `DwmExtendFrameIntoClientArea`/`DwmEnableBlurBehindWindow`: documentadas (Win10/11 legados).
  - `SetWindowCompositionAttribute` (`ACCENT_ENABLE_ACRYLICBLURBEHIND`): **não documentada**, frágil entre builds; evitar.
  - Acrylic/blur "de verdade" dentro do conteúdo: Windows.UI.Composition (`SpriteVisual` + `CompositionEffectBrush`/`GaussianBlurEffect` com backdrop) via DirectComposition/WinRT (documentado), ou render próprio com Direct2D + efeito de blur sobre captura (cara).
- Recomendação de risco: janela da Dock sem moldura, `WS_EX_NOREDIRECTIONBITMAP`, swapchain composition + DirectComposition; backdrop via API documentada, com fallback para cor sólida translúcida em Win10/versões sem backdrop.
- Limitações: efeito de vidro "líquido" avançado exige shader próprio (D3D11); custo de GPU contínuo — medir.

## 6. Prioridade 4 — Janelas e mídia (APIs públicas)

- **Mídia:** o Taskbar Fluent Media Player (MIT, `explorer.exe`) fala em "media sessions" e usa WASAPI loopback + FFT para o visualizador e LRCLIB (lrclib.net) para letras sincronizadas (só título/artista; opt-in); a API exata de mídia **não foi confirmada no trecho lido** (flags de link `-lwindowsapp -lruntimeobject` sugerem WinRT, inferência). Para nós: `Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager` (WinRT público, via crate `windows`): `RequestAsync`, `GetCurrentSession`, eventos `CurrentSessionChanged`/`MediaPropertiesChanged`/`PlaybackInfoChanged`, `TryTogglePlayPauseAsync`/`TrySkipNextAsync`, thumbnail da capa. Sem injeção. Mini-player "Island": ideia de UX apenas (Island Media Controls **não verificado**).
- **Visualizador:** `IAudioClient` WASAPI loopback + FFT — documentado; opcional, pós-v0.1.0.
- **Itens da Dock (janelas abertas):** `EnumWindows`/`SetWinEventHook(EVENT_OBJECT_CREATE/DESTROY/SHOW/HIDE, WINEVENT_OUTOFCONTEXT)` — out-of-context não injeta DLL (documentado, **fora do escopo de "hook invasivo"**: é observação passiva); filtro de janelas de aplicativo (WS_EX_TOOLWINDOW, owner, cloaked via `DWMWA_CLOAKED`). Ativar/trazer à frente: `SetForegroundWindow`/`ShowWindow` com as restrições do Windows (foco). Ícone: `WM_GETICON`/`GetClassLongPtr` ou ícone do executável; AppUserModelID via `SHGetPropertyStoreForWindow`.
- **Reservar espaço de tela (app bar):** `SHAppBarMessage` (ABM_NEW/ABM_SETPOS) — documentado; alternativa sobreposta sem reservar. Posição/tamanho do taskbar nativo para convivência: `SHAppBarMessage(ABM_GETTASKBARPOS)`.
- Os Stylers de taskbar/menu iniciar/central de notificações (XAML do shell) não têm equivalente seguro; **não verificados** nesta rodada e **fora de escopo**.

## 7. Recomendações para a v0.1.0

1. **Magnificação:** falloff cosseno, `R ≈ 2,2 × largura do ícone` (~110 px), `M = 1,7`, easing exponencial `k = 24`, fade de foco 120 ms, layout por soma acumulada de larguras escaladas centralizado, teto de largura com redução proporcional de M. Tudo configurável em arquivo; valores iniciais são palpite a calibrar em uso.
2. **Genie fora da v0.1.0.** Entregar apenas animações da própria Dock; PoC B (thumbnail DWM numa janela própria, só ao minimizar via clique na Dock) em branch/crate separado, avaliar aceitabilidade da animação nativa duplicada.
3. **Material:** backdrop via `DWMWA_SYSTEMBACKDROP_TYPE` + `DWMWA_WINDOW_CORNER_PREFERENCE` com fallback translúcido; nada de `SetWindowCompositionAttribute`.
4. **Janelas/mídia:** itens via `SetWinEventHook` out-of-context + `EnumWindows`; mídia via `GlobalSystemMediaTransportControlsSessionManager` (mini-player pode ficar para v0.2).
5. **Higiene de licença:** nenhum trecho de mod copiado; MacOS Style Dock (GPL-3.0) e Taskbar Dock Animation (licença não verificada) só como inspiração; registrar a decisão em `DECISIONS` do projeto quando existir.
6. Verificar antes da implementação: protocolo "WinMac Dock" do mod de minimize (se for compatível, vira feature futura) e o comportamento real de animações nativas de minimize.

## 8. Fontes

- https://github.com/ramensoftware/windhawk (GPL-3.0) e https://raw.githubusercontent.com/ramensoftware/windhawk/main/ARCHITECTURE.md
- https://github.com/ramensoftware/windhawk-mods (HEAD `ef9b60c1d6fce206c14905657af10ad521763b5a`)
- https://raw.githubusercontent.com/ramensoftware/windhawk-mods/main/mods/taskbar-dock-animation.wh.cpp (v1.9.3; commit do arquivo `b5bf7afcf81ea5092437eb1a369840e068b3b6bf`)
- https://raw.githubusercontent.com/ramensoftware/windhawk-mods/main/mods/macos-minimize-animation.wh.cpp (v3.3.0, MIT)
- https://raw.githubusercontent.com/ramensoftware/windhawk-mods/main/mods/macos-style-dock.wh.cpp (v1.2.7, GPL-3.0)
- https://raw.githubusercontent.com/ramensoftware/windhawk-mods/main/mods/invisible-borders.wh.cpp (v1.0.0)
- https://raw.githubusercontent.com/ramensoftware/windhawk-mods/main/mods/taskbar-fluent-media-player.wh.cpp (v1.7.1, MIT)
- https://windhawk.net/mods (listagem; Island Media Controls e Stylers apenas listados)
- Documentação Microsoft das APIs citadas na seção 5 e 6: **não consultada nesta rodada**; confirmar assinaturas e versões mínimas de Windows antes de implementar.
