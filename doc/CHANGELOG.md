[Não publicado]: https://github.com/Victorkaue333/WinMcDock/commits/main

# Changelog — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Todas as mudanças relevantes deste projeto são registradas aqui.
Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) · Versões: [SemVer](https://semver.org/lang/pt-BR/).

Tipos usados: Adicionado (Added), Alterado (Changed), Depreciado (Deprecated), Removido (Removed),
Corrigido (Fixed), Segurança (Security). Versões da mais recente para a mais antiga.

> Contexto: [`../PROJECT_CONTEXT.md`](../PROJECT_CONTEXT.md) · Visão geral: [`../README.md`](../README.md) ·
> Índice da documentação: [`README.md`](README.md).
> Projeto pré-1.0. A versão inicial planejada é **0.1.0**; nenhuma versão, tag ou release foi publicada.
> Regra: só entra aqui o que de fato mudou no repositório. Funcionalidade planejada não é registrada como entregue.

## [Não publicado][Não publicado]

Fase 0 — Product Foundation. **Só documentação**: não existe código-fonte, diretório `desktop/`, projeto Cargo,
binário nem pipeline. Nenhuma funcionalidade do produto foi implementada.

### Adicionado

- Temas da Dock (RF-037, pedido do mantenedor em 17/dez/2026, spec [`specs/temas-da-dock.md`](specs/temas-da-dock.md)). Aparência ganha a galeria "Tema da Dock": cartões desenhados pelo próprio pintor da Dock sobre um papel de parede pequeno, com Padrão (o material e o tema claro/escuro de antes), Orvalho, Ardósia, Lume, Âmbar, Linho e Névoa, e os "Especiais" Crepúsculo (degradê violeta-magenta, borda e brilho neon) e Solstício (noite de inverno com borda e brilho dourados). "Personalizar este tema" junta, por cima de qualquer tema, cor de destaque (nova), cor do fundo, opacidade, borda e brilho (novos, liga/desliga), cantos e o indicador de app aberto, que saiu de Janelas. "Restaurar este tema" volta tudo ao padrão. O pintor ganhou preenchimento horizontal, borda de 1 a 2 DIP e brilho (a sombra centrada na cor do brilho, quatro camadas dentro dos 5 DIP já reservados, sem desfoque). Config: `appearance.dock_theme`, `border` e `glow` (padrões `standard`/tema); a antiga `border_glow` só é lida (ligada vira brilho ligado). Contraste testado em todo tema, opacidade, fundo e destaque. Por quê: o mantenedor quer temas com personalidade além dos quatro materiais, sem copiar nomes nem cores da Dock de referência.
- Minimizar no ícone (RF-005, PoC-22, "Minimizar no ícone" aprovado pelo mantenedor em 17/dez/2026). Ao minimizar ou restaurar pela Dock, a janela encolhe até o ícone e volta dele em 250 ms (Janelas → "Efeito ao minimizar", Nenhum/Escala, padrão Escala; movimento reduzido desliga). A PoC-22 mostrou que o Windows não manda `HSHELL_GETMINRECT` a uma janela registrada fora do shell, então o efeito é próprio: miniatura DWM numa janela transparente que não recebe clique, criada só durante o efeito, com a animação do Windows desligada naquela janela até o fim. Minimizar pela barra de título continua com a animação do Windows. Opcional "Janelas minimizadas na Dock" (padrão desligado): cada janela minimizada aparece como miniatura ao vivo antes da Lixeira e o clique a restaura. Por quê: paridade com a Dock do macOS sem API não documentada.
- Teclado e leitor de tela na Dock (RF-036, ADR-022, "Teclado + acessível" aprovado pelo mantenedor em 17/dez/2026). Um atalho global (Geral → "Atalho para focar a Dock", padrão Win+Shift+D; Win+Alt+D já é do Windows) leva o foco à Dock. ←/→ Home/End movem o anel de foco, Enter/Espaço ativam, Shift+F10/Menu abrem o menu e Esc devolve o foco. Uma Dock oculta automaticamente aparece durante o modo. O Narrador e outros clientes UI Automation leem a Dock principal: nome, papel, estado e retângulo de cada item, e Invoke. Com o alto contraste do Windows, a Dock usa as cores do sistema. Por quê: sem isso, a Dock (janela layered desenhada na CPU) era invisível para leitores de tela e inútil sem mouse.
- Paridade com a Dock do macOS, ganhos rápidos (aprovados pelo mantenedor em 17/dez/2026). Soltar arquivos ou pastas do Explorer sobre o ícone de um app (fixado ou em execução) destaca o ícone e abre os itens com aquele app (`ShellExecuteEx` com os caminhos como argumentos; app empacotado por `ActivateForFile`); entre ícones nada muda, um app arrastado continua sendo fixado e a Lixeira segue igual (RF-009). Menu de contexto do app (RF-008): lista das janelas abertas (o clique ativa), "Abrir ao iniciar" (valor por usuário em `HKCU\...\Run`, oculto para apps empacotados), "Mostrar no Explorer", "Sair" (no lugar de "Fechar janela(s)", mesmo pedido de fechamento) e, com Shift, "Forçar saída…" com confirmação, nunca no próprio processo, em processos críticos nem nos hospedeiros do shell; janela minimizada ganha "Restaurar" e "Fechar". Tooltip: o nome some só quando a prévia mostra aquele mesmo app (antes, passar de um app com prévia para outro item apagava o nome do novo item até sair dele); tooltip e prévia usam o mesmo token de distância (`TOOLTIP_GAP`, 10 DIP; o tooltip estava a 8, a prévia já estava a 10). Por quê: o relatório de lacunas frente ao macOS apontou essas três como alto valor e baixo custo.
- Ocultação automática da Dock (RF-013, aprovada pelo mantenedor em 17/dez/2026): Geral → "Ocultar e mostrar a Dock automaticamente" (`behavior.auto_hide`, padrão desligado) com "Espera para mostrar" (`auto_hide_show_delay_ms`, 200 ms) e "Espera para esconder" (`auto_hide_hide_delay_ms`, 500 ms). A Dock desliza para fora (280 ms, `ease_out_cubic`; instantâneo com movimento reduzido) quando o cursor sai e volta quando ele encosta na borda de baixo do monitor; cada cópia de monitor se oculta sozinha. Fica visível com Control Center, menu, painel da bandeja, prévia, arraste, abertura de app ou foco por teclado. Com ela ligada a barra principal não reserva faixa de AppBar (janelas maximizadas usam a tela toda) e a barra nativa continua oculta; desligar reserva de novo. Borda detectada pela própria janela (faixa de 2 px com alfa 1), sem hook nem polling; timers só durante o deslize ou um atraso pendente. Por quê: antes só a barra do Windows tinha auto-hide; a Dock nunca se escondia.
- Painéis próprios da bandeja (RF-011, ADR-021, decisão do mantenedor em 17/dez/2026): o clique em volume, rede ou idioma da pílula abre um painel da Dock centrado acima do segmento, na Dock principal ou na cópia do outro monitor, no lugar dos painéis do Windows, que ancoravam na barra nativa oculta. Volume: nível, mudo e a lista de saídas (fones, caixas de som, Bluetooth), com troca por `IPolicyConfig` (exceção não documentada) e recuo para `ms-settings:sound`. Rede: Wi-Fi ligado/desligado, redes com sinal e cadeado, conexão por perfil salvo (sem pedir senha), "Conectado por cabo", Bluetooth ligado/desligado e links. Idioma: idiomas e layouts instalados com o atual marcado; o clique troca o idioma da janela que estava em primeiro plano. Fecha com novo clique, clique fora, Esc ou troca de app; sem timer parado. Novas capacidades `wifi` e `bluetooth`; `output_device_switch` passa a Degradado quando `IPolicyConfig` existe.
- Control Center, Animações / Layout / Janelas (referência de layout pedida pelo mantenedor, 17/dez/2026): "Movimento" em três cartões (Nenhum, Crescer, Lente; `magnification.style`, configs antigas: ligado→Lente, desligado→Nenhum), "Ao abrir um app" Nenhuma/Pulo/Pulso/Tremor (`animations.launch_style`; repete até a janela do app aparecer ou 8 s, sem timer ocioso), "Prévia das janelas" Rápida/Normal/Calma no lugar do slider de atraso, "Roda sobre um app" (`windows.wheel_cycles_windows`), grupo "No fim da Dock" com a nova engrenagem que abre o Control Center (`system_items.settings`; Lixeira e Visão de Tarefas ficam só em Itens da Dock) e "Altura da barra" (ícone + 2 × folga de 2–16 DIP; reusa `layout.dock_height`). A linha "Borda", de opção única, saiu do Layout. Faixas do Layout ampliadas para a barra poder ficar bem menor ou maior: ícone 24–64 DIP (antes 40–48), espaçamento 2–16 (antes 6–10), margem inferior 0–24 (antes 8–12); padrões mantidos. Por quê: o salto e a magnificação eram só liga/desliga e a Dock não tinha atalho para os ajustes.
- Pré-visualização de janelas (RF-019, PoC-13): parar o cursor sobre um app aberto na Dock mostra, acima do ícone, uma miniatura ao vivo de cada janela (até 4), via `DwmRegisterThumbnail` numa janela layered própria que não pega foco. Cada cartão tem título e ×; o clique ativa a janela; janela minimizada mostra ícone e título; o app que toca mídia ganha ⏮ ⏯ ⏭. As miniaturas existem só com o popup visível; a capacidade `thumbnails` passa a Suportado. O popup some com fade de 100 ms (na hora com movimento reduzido), acompanha janelas abertas e fechadas por qualquer meio pelos eventos de janela (fecha quando some a última) e funciona também nas cópias da Dock dos outros monitores, ancorado no ícone e na área de trabalho daquele monitor. Sem nenhuma miniatura ao vivo (ex.: Spotify minimizado) o popup vira um cartão compacto — ícone à esquerda, título em até 2 linhas e nome do app — em vez de uma caixa vazia; com miniatura, a caixa é o tamanho exato da fonte (sem tarja) e os controles de mídia ficam 8 DIP abaixo, centrados; segue o tema claro/escuro da Dock. O popup fica 10 DIP acima do topo da cápsula (ou do ícone ampliado, se for mais alto) e não mais acima do topo da janela da Dock, que inclui a folga da ampliação e da dica (ficava ~90 px longe do ícone). Arquivos: `platform/windows/thumbnail.rs`, `presentation/preview_painter.rs`, `application/preview.rs`. Por quê: o mantenedor pediu a prévia que a barra do Windows mostra (ex.: Spotify).
- Control Center, páginas Geral e Sobre de ponta a ponta. Geral: abrir as pastas de configurações e de registros, e "Restaurar padrões" que só mexe no início com o Windows se o usuário pedir. Sobre: atualização iniciada pelo usuário (ADR-019, RF-034) com "Verificar atualizações", "Atualizar e reiniciar", "Ver novidades", estado e erros em pt-BR, opção "Verificar ao abrir" (`updates.check_on_start`, padrão desligado), e links para o repositório e as issues. O exe relançado espera o processo antigo sair antes de pegar a instância única e apaga as sobras da troca depois que a Dock aparece. Por quê: o mantenedor pediu cada tela funcionando e aprovou o ADR-019.
- Control Center: página Janelas real (`ui/pages/windows.slint`, sai o "Em breve"). Opções:
  - clique no app aberto minimiza a janela;
  - mostrar apps abertos não fixados, com separador opcional antes deles (desligado por padrão, a pedido do mantenedor);
  - indicador ponto, linha ou desligado;
  - prévia das janelas ao passar o mouse, com atraso de 200–800 ms (`windows.previews_enabled`, `windows.preview_delay_ms`, RF-019);
  - Visão de Tarefas na Dock.
  Por quê: o mantenedor pediu cada tela do Control Center funcionando de verdade. As linhas planejadas "Reordenar arrastando" e "Atalho de teclado" saíram desta página.
- Centro de Controle, páginas Monitores e Desempenho reais (antes prévias "Em breve"). Monitores: lista dos monitores e escolha do monitor da Dock (`monitors.target`; padrão "Todos os monitores", uma Dock em cada tela, em `application/multi_dock.rs`), aplicada na hora, com volta ao principal se o monitor sair e fixa no principal com a barra principal. Desempenho: memória, CPU, threads e handles do próprio WinMcDock, atualizados a cada 1 s só com a página aberta, e "Modo economia" (magnificação desligada + reduzir movimento). Por quê: o mantenedor pediu cada tela funcionando de ponta a ponta.
- Island (RF-033): detecção genérica de "apps usando o microfone" (`core/mic.rs`, `platform/windows/mic.rs`), só por Core Audio documentado e por eventos, sem polling; ainda não ligada à Island. Por quê: o mantenedor quer ver na Island quando está gravando (ex.: ditado no Touch Speaker), sem hack por app.
- Barra principal (RF-016, ADR-020): opção "Usar a WinMcDock como barra principal" em Sistema (`behavior.hide_native_taskbar`, padrão desligado), aplicada na hora, sem reiniciar. Ligada:
  - a barra do Windows some (auto-hide documentado + ocultar as janelas da barra);
  - a Dock reserva a sua faixa como AppBar na borda inferior do monitor principal e se ancora nela, e janelas maximizadas param acima;
  - tudo roda numa thread própria com janela oculta (`platform/windows/primary_bar.rs`), que recebe os avisos da AppBar e `WM_ENDSESSION`.
  A restauração acontece ao desligar, ao sair, em panic, em `WM_ENDSESSION`, por arquivo de estado no início seguinte e por `windock.exe --restore-taskbar`. Os módulos `taskbar.rs` e `appbar.rs` vêm da PoC-12 (resultado na PLATFORM-INTEGRATION 6.1). Por quê: o mantenedor pediu a WinMcDock como barra principal, sem sobrepor a barra nativa.
- Desligar a WinMcDock (pedido do mantenedor, 17/dez/2026): botão "Desligar…" em Sistema, com confirmação ("A WinMcDock será fechada e a barra do Windows volta…"), e o item da bandeja renomeado para "Desligar a WinMcDock (voltar à barra do Windows)". Os dois usam a mesma saída limpa (`App::quit`): remove a AppBar, restaura a barra e encerra. Teste: `WINMCDOCK_INSTANCE` troca o nome da instância única, para uma cópia de teste rodar ao lado da Dock do usuário.
- Dock (RF-011, RF-009, 0.1.0): aviso de volume (HUD) acima do item de volume em toda mudança de volume/mudo, some
  ~1,4 s depois por timer único e respeita tema e redução de movimento; itens Visão de Tarefas (Win+Tab por `SendInput`)
  e Lixeira (ícone de sistema vazia/cheia por `SHGetStockIconInfo`, estado por `SHChangeNotifyRegister` sem polling,
  abrir e "Esvaziar Lixeira" com a confirmação do Windows); Iniciar e Pesquisa agora acionam Win e Win+S. Menu de
  contexto nos itens (fixar/desafixar, abrir/nova janela, mostrar, minimizar, fechar janelas por `WM_CLOSE`, mover
  para a esquerda/direita, Opções da Dock…), com o foco devolvido ao app depois. Arrastar para reordenar com
  deslizamento dos vizinhos, arrastar para fora para desafixar e soltar `.exe`/`.lnk`/app do Iniciar vindo do
  Explorer para fixar na posição (alvo OLE). Nova seção `system_items` na config (Iniciar, Pesquisa, Visão de
  Tarefas, Lixeira; padrão ligados). Motivo: pedidos do mantenedor (16/dez/2026).
- Dock (RF-009, 17/dez/2026): arraste refeito sobre um modelo puro testado (`view::drag_target`): limiar de 4 px,
  índice pelo layout ampliado, todo fixado vai a qualquer posição nos dois sentidos, app em execução arrastado para
  os fixados é fixado, fixado solto na Lixeira é desafixado, arquivos/pastas do Explorer soltos na Lixeira vão para a
  Lixeira (`IFileOperation` + `FOFX_RECYCLEONDELETE`/`FOF_ALLOWUNDO`/`FOF_WANTNUKEWARNING`; o alvo responde
  `DROPEFFECT_NONE` para a origem nunca apagar os originais). Primeira execução importa os fixados da barra nativa
  (`.lnk` + `PKEY_AppUserModel_ID`, sem o blob Taskband não documentado). Motivo: o mantenedor só conseguia arrastar
  um item e pediu Lixeira estilo macOS.
- Dock (RF-011, 17/dez/2026): seta "^" **Mostrar ícones ocultos** à esquerda do volume (`system_items.tray_overflow`,
  padrão ligada) que abre o painel de ícones ocultos do Windows com Win+B e Enter por `SendInput`; os ícones de
  terceiros continuam sem API pública (PoC-14; `third_party_tray` passa a Degradado). Com a barra nativa oculta
  ("barra principal") o painel não abre (verificado), então a seta não aparece nesse modo. Motivo: pedido do mantenedor.
- Dock (RF-009, 17/dez/2026): fixado acende com o app aberto em vez de duplicar. A janela entra no fixado por
  AppUserModelID igual, exe igual (sem `\\?\`, sem caixa) ou pelo exe real de launchers Squirrel (Discord, GitHub
  Desktop: mesma pasta do `.lnk` e mesmo nome ou nome nos argumentos); de várias janelas com AUMID próprio (perfis do
  Chrome) só o primeiro grupo entra, os outros ficam separados. Fixados antigos por `.lnk` viram exe na inicialização.
  Ícone por janela via `PKEY_AppUserModel_RelaunchIconResource` (ícone do perfil do Chrome), com volta ao ícone do exe
  quando falha ou sai todo transparente. Motivo: Chrome, Cursor e Discord apareciam duas vezes e o 0.1 mostrava
  quadrados vazios.
- Dock (RF-009, RF-011, 17/dez/2026): apps empacotados (WhatsApp, Claude) acendem o fixado: sem AUMID na janela, vale
  o do processo (`GetApplicationUserModelId`); fixados do catálogo (só AUMID) ganham o exe do atalho com o mesmo AUMID
  (barra e menu Iniciar). Ícone em branco cai para o próximo (janela → app → exe) e o cache antigo é descartado. A seta
  "^" aparece em todos os modos (com a barra nativa oculta ela é mostrada sem ativar enquanto o painel está aberto;
  verificado: o painel abre acima da Dock) e os controles ficam numa cápsula compacta `^ | rede | volume | idioma`, com
  o relógio fora. Motivo: o mantenedor via só o Cursor aceso e pediu a seta e a cápsula do Doca.
- Dock (RF-011, 17/dez/2026): o painel de ícones ocultos do Windows é movido para o centro acima da seta "^" da Dock
  (`SetWindowPos` sem ativar, esperado por evento `SetWinEventHook`, sem polling; reposto se o Explorer o devolver).
  Clique em volume, rede e idioma deixa de abrir os painéis do Windows (eles ancoram na barra nativa); painéis
  próprios ficam com outro trabalho. Botão direito na cápsula: atalhos do Configurações (saída, mixer, Bluetooth, som,
  rede). App aberto não fixado sem `RelaunchIconResource` (ex.: Touch Speaker) agora ganha ícone: o primeiro pedido
  de ícone não depende mais da janela. Relógio, cápsula, ícones de sistema, indicadores e badge escalam com o tamanho
  do ícone (24–64); relógio de 2 linhas só quando cabe. HUD de volume com glifo legado (MDL2) e nível 0 sem o glifo de
  mudo; sombra do tema claro mais suave; ícone ampliado com reamostragem melhor. Motivo: pedidos do mantenedor e
  auditoria de UI.

- Atualização pelo próprio app, **proposta e ainda não ligada à UI**:
  - ADR-019 (Proposta) e RF-034, condicionado ao ADR-019 no marco 0.1.0;
  - modelo de ameaças no `SECURITY.md`;
  - `desktop/src/core/update.rs`: SemVer, seleção de assets, prefixo de URL confiável e `SHA256SUMS`;
  - `desktop/src/platform/windows/updater.rs`: WinHTTP com timeouts e teto de tamanho, SHA-256 por CNG, troca no lugar com rollback, relaunch e limpeza;
  - features `Win32_Networking_WinHttp` e `Win32_Security_Cryptography` do `windows`, sem crate nova.

  Motivo: o mantenedor quer atualizar a cópia baixada no próprio lugar. A verificação só acontece por pedido do usuário, porque o CLAUDE.md proíbe rede não pedida e atualização silenciosa.
- Ilha (RF-033, RF-027): pílula de mídia no topo central do monitor principal, com capa, título e glifo estático; abre um
  cartão com artista, progresso extrapolado e anterior/tocar-pausar/próxima depois de 250 ms de hover, e fecha 600 ms
  depois que o ponteiro sai. Seguida por eventos do GSMTC, sem polling; some sem sessão de mídia. Nova seção `island`
  na config (`enabled`, `show_media`, padrão ligados), aplicada ao vivo. A capa é decodificada em memória (feature
  `Graphics_Imaging` do crate `windows`) e nunca vai para disco nem log. `MediaSnapshot` passou para `core::media`.
  As barras de nível da pílula se movem a ~15 fps só com mídia tocando e movimento permitido, guiadas pelo pico do
  dispositivo de saída (`IAudioMeterInformation`, sem captura de áudio); pausada ou com redução de movimento, ficam
  estáticas e sem timer. Visual do cartão no material escuro próprio pedido pelo mantenedor.
  Avisos na Ilha (PoC-11): aviso novo aparece ~3 s como linha "App · título" acima da mídia; o cartão ganha o chip do
  último aviso (abre o app pelo AUMID) e o rodapé "Avisos recentes · N" com "Ver" (central de notificações). Lidos a
  cada 5 s numa thread própria, só com `island.show_notifications`, porque `NotificationChanged` falha sem pacote
  (`0x80070490`); exceção ao ADR-007 aprovada pelo mantenedor em 17/dez/2026. Em tela cheia a Ilha some e a leitura
  pausa. Novos campos `island.always_show` (padrão desligado) e `island.show_notifications` (padrão ligado).
  Microfone na Ilha (`island.show_mic`, padrão ligado): "App · gravando" por ~4 s quando um app começa a gravar, depois
  um ponto vermelho enquanto durar; nome pela descrição do executável. Nova capacidade `mic_activity` em Sistema.
  Ligar "Mostrar avisos recentes na Ilha" pede o acesso às notificações ao Windows quando ainda não há permissão.

- `desktop/scripts/dev-live.ps1`: ciclo de desenvolvimento ao vivo. Quando o código muda, recompila em release e reinicia a
  Dock em execução com o build novo. Para isso roda uma cópia do exe, o que deixa `target/` livre para o cargo. O modo `-NoBuild` só
  reinicia quando outro processo gera o exe. Motivo: o mantenedor quer ver as mudanças dos agentes na tela em tempo real.
- Control Center redesenhado tela a tela (11 páginas, uma por arquivo em `desktop/ui/pages/`):
  - sidebar agrupada com ícones e "Em breve";
  - linhas com ícone, título e descrição;
  - `SegmentedControl`, `OptionCard`, `InfoBanner` e `StatusTag` compartilhados;
  - prévias honestas das páginas futuras;
  - busca refeita a partir dos títulos reais;
  - tradução en completa.

  Motivo: o mantenedor pediu algo tangível. A análise do Doca mostrou que essa anatomia de linha funciona, e também as falhas de acessibilidade
  a evitar. Captura sem janela para revisão visual: `render_test` (teste ignorado).
- Control Center: página "Itens da Dock" (id `items`, primeira do grupo Dock) com os apps fixados, mover para cima/baixo e
  remover, e o seletor "Adicionar à Dock" (apps instalados, pesquisa local por nome); grupo "Ilha" real em Multimídia (mostrar a Ilha, mostrar o que está tocando), que deixa de ser "Em breve"; ícone
  em cada recurso da página Sistema e motivos traduzidos (o texto técnico fica só no log). Motivo: o mantenedor quer
  organizar a Dock sem arrastar e ligar a Ilha pelo Control Center.
- PRD: RF-027 (mídia em reprodução) e RF-033 (Ilha), pedidos do mantenedor e embasados pela PoC-20 (mídia viável sem
  pacote) e pela PoC-11 (avisos lidos sem pacote nesta máquina). Resultados das duas PoCs em `doc/PLATFORM-INTEGRATION.md` §6.1.
- `doc/COMPETITIVE-ANALYSIS.md` — análise do Doca (dock comercial da Microsoft Store), feita com 15 capturas do
  mantenedor e com uma observação ao vivo só de leitura (UIA, consumo medido). Classifica cada recurso em adotar na 0.1.0,
  backlog ou rejeitar. Motivo: priorizar o Control Center e o backlog com base em evidência, sem copiar marcas nem ativos.
- `doc/BRIEFING.md` — briefing do produto: problema, oportunidade, público, objetivos, referências (Dock do macOS
  como inspiração, com identidade visual própria), diferenciais, escopo, restrições, premissas, riscos e indicadores.
- `doc/STACK.md` — stack aprovada, candidatas com critério de decisão, tecnologias proibidas e licenças
  (incluindo a licença do Slint e o requisito de atribuição).
- `doc/PLATFORM-INTEGRATION.md` — matriz de compatibilidade Windows 11 × Linux (X11, Wayland KDE Plasma,
  Wayland GNOME), APIs candidatas, limites, fallbacks e as provas de conceito PoC-01..PoC-18.
- `doc/DECISIONS.md` — registro de decisões ADR-001..ADR-015 (aceitas, propostas e pendentes).
- `doc/QUALITY.md` — estratégia de testes, quality gates planejados e metodologia de benchmark para as metas
  de performance.
- `doc/DESIGN.md` §2.1 — leitura das referências visuais do mantenedor (`assets/`): o que vira regra e o que é só
  ilustrativo (badges, reflexo forte). Pendência aberta: raio em cápsula × 20–24 DIP.
- `doc/DESIGN.md` §2.2 e §13–15 — direção visual do mantenedor: referências (Apple HIG, Meta Astryx, Muse),
  identidade da marca em pixel art com a aplicação de cada arquivo de `assets/references/identidade/`, paleta
  inicial como tokens semânticos dark/light (Brand Blue `#0088F5`), tokens e comportamento do Control Center e
  biblioteca de componentes. Motivo: alinhar Dock, Control Center e marca antes da implementação da UI.
- `doc/DESIGN.md` §2.3 — leitura de `assets/references/high-fidelity/` (acabamento da Dock por preset, indicador
  ativo em pílula azul, coexistência com a barra nativa) e `inspiration/` (Apple, Muse, Linear, Raycast). Reflexo e
  brilho passam a ser opcionais e saem da 0.1.0, como o mantenedor anotou nos conceitos.
- `doc/templates/README.md` e os templates `TEMPLATE-adr.md`, `TEMPLATE-handoff.md`,
  `TEMPLATE-benchmark-report.md` e `TEMPLATE-bug-report.md`.

### Alterado
- Visual da Dock mais limpo, a pedido do mantenedor: Iniciar, Pesquisa, Visão de Tarefas e Configurações sem o quadrado atrás (destaque só ao passar o mouse); sem as linhas de divisão (fica só o espaço entre os grupos); relógio maior (fonte 12 → 14 DIP).

- Código organizado em uma pasta por funcionalidade ou tela (refactor, sem mudança de comportamento; pedido do mantenedor em 17/dez/2026): cada módulo filho de uma camada ou de um módulo contêiner (`application/`, `application/shell/`, `core/`, `animation/`, `config/`, `config/schema/`, `diagnostics/`, `icons/`, `platform/windows/`, `presentation/`, `control_center/pages/`) passa de `foo.rs` para `foo/mod.rs` (109 arquivos), e cada página do Control Center vai para `ui/pages/<página>/<página>.slint` (`future.slint` vira `media/media.slint`). A árvore de módulos não muda: caminhos `crate::`, nomes de teste e alvos de log são os mesmos. Mesma lista de testes (329), mesmas imagens do Control Center byte a byte. Por quê: cada agente ou funcionalidade acrescenta arquivos na própria pasta sem tocar arquivos de outra.

- Control Center, acabamento das páginas (auditoria de UI, 17/dez/2026): presets e estilos de ícone com rótulo em pt-BR ("Vidro moderno", "Vidro fosco", "Mínimo", "Original", "Arredondado"; o inglês segue na interface em inglês); Multimídia sem etiquetas "Planejado" (as linhas dizem onde ficam os controles de mídia e a troca da saída de som; vários players e microfone na Dock, que não existem, saíram); Monitores explica em cada monitor bloqueado por que ele não pode ser escolhido com a barra principal ligada; "Indicadores de execução" sai de Sistema (fica em Janelas, mesma chave `indicators.show_running`); Desempenho com "Linhas de execução", "Identificadores" e "Medindo…" no lugar de "…"; app empacotado em Itens mostra "App da Microsoft Store ou do Windows" em vez do AppUserModelID; Geral sem o aviso repetido de Restaurar; Sistema com a descrição da barra principal curta e o `--restore-taskbar` no aviso abaixo; setas desabilitadas mais apagadas no tema claro. O render sem janela das páginas agora desenha a prévia com o painter real e capacidades de um Windows 11 típico. Por quê: textos em inglês, linhas "Planejado" e controles cinza sem motivo davam cara de produto inacabado.
- "Usar a WinMcDock como barra principal" (`behavior.hide_native_taskbar`) passa a vir **ligada por padrão**: ao ligar a WinMcDock a barra do Windows some sozinha (primeira execução e config antiga sem a chave); config que diz `false` continua desligada. Restauração inalterada: desligar no Control Center, "Desligar a WinMcDock", saída normal, panic, reparo no início seguinte e `--restore-taskbar`. A seção "Monitores" do DESIGN também passa a dizer que cada cópia da Dock reserva a sua faixa. Por quê: decisão do mantenedor em 17/dez/2026 (nota no ADR-020).
- Código reorganizado por funcionalidade (17/dez/2026), sem mudança de comportamento: `application/shell/` (um arquivo por funcionalidade), `presentation/control_center/pages/` (um arquivo por página), `config/schema/` (um arquivo por seção, mesmo formato JSON) e regras puras movidas para `core` (`drag`, `pins`, `notice`). Detalhe em [`ARCHITECTURE.md`](ARCHITECTURE.md). Por quê: agentes em paralelo editavam os mesmos arquivos e se atropelavam.
- Control Center, Layout e Animações: textos honestos sobre o que cada controle faz. As bordas esquerda e direita aparecem como "Em breve", e a escolha do monitor aponta para a página Monitores. Com a barra principal ligada, a margem inferior avisa que também define a faixa reservada. O salto avisa que vale para app aberto pela Dock, e "Reduzir movimento > Sistema" diz que segue "Efeitos de animação" do Windows. Por quê: auditoria da onda 4; pelo código, todo controle das duas páginas chega à Dock ao vivo (`apply_config` → `apply_visuals`).
- Ícones no estilo Rounded: o tile agora é preenchido com a cor do próprio ícone, e não mais com o cinza neutro. Usa
  a borda externa da arte; se o logo sumir nela, um tom contrastante (≥ 3:1). Logos multicoloridos recebem um neutro
  claro. O tile ganhou filete interno, e o logo passou a ocupar ~80% dele. Motivo: no teste real, logos redondos (Discord, Spotify, Chrome)
  deixavam cantos cinza vazios. O formato do cache de ícones subiu para a versão 2, e os tiles antigos são refeitos.
- `doc/DECISIONS.md`: ADR-016 (renderização híbrida: Dock em janela Win32 layered + tiny-skia/ab_glyph; Control Center em Slint com renderizador software), ADR-017 (toolchain GNU + MinGW) e ADR-018 (`thiserror`, `tracing-subscriber`). ADR-003 aceita para o Control Center, ADR-008 aceita com fallback tintado e ADR-010 substituída. `doc/PLATFORM-INTEGRATION.md` §6.1 com os resultados das PoC-01..05 e PoC-19. Motivo: PoCs executadas em 17/dez/2026; o Slint com OpenGL mediu 171 MB, contra 19,6 MB da Dock layered.
- RF-025 Mostrar área de trabalho (Show Desktop) adicionado como prioridade da 0.1.0: `doc/PRD.md` (requisito, marco 0.1.0 e item 14 do backlog), `doc/DESIGN.md` §3 (botão depois do relógio, com divisor), `doc/PLATFORM-INTEGRATION.md` (`IShellDispatch4::ToggleDesktop`, matriz e PoC-19) e contratos em `desktop/` (`DockItem::ShowDesktop`, `Command::ToggleDesktop`, `Capabilities::show_desktop`, trait `DesktopToggle`, `behavior.show_desktop_button`). Motivo: pedido do mantenedor (17/dez/2026). O marco 0.1.0 do PRD passa a seguir o escopo do plano de execução da v0.1.0.
- `CLAUDE.md` §13/§18 e `AGENTS.md` — regra "Graphify primeiro": antes de qualquer implementação, consultar o grafo
  em `graphify-out/` (`graphify query`), e atualizá-lo ao terminar. Motivo: pedido do mantenedor, para que agentes
  partam do mapa do projeto em vez de varrer arquivos.
- Documentação herdada de outro projeto reescrita para o WinMcDock: `README.md`, `AGENTS.md`, `CLAUDE.md`,
  `PROJECT_CONTEXT.md`, `SECURITY.md`, `doc/PRD.md`, `doc/ARCHITECTURE.md`, `doc/DESIGN.md` e os templates de
  `doc/templates/feature/`. Por quê: o conteúdo descrevia outro produto (web, outra stack) e contradizia o
  WinMcDock em plataforma, arquitetura, licença e processo.
- `doc/PRD.md` passa a ter RF-001..RF-024, RNF-001..RNF-020 (metas preliminares, não medidas), roadmap das
  Fases 0–7 e a proposta de escopo do marco 0.1.0.
- Escopo de plataforma: aplicação nativa multiplataforma em Rust, com Windows 11 como primeira plataforma e Linux
  planejado (Fase 7), atrás de uma camada de abstração de plataforma com capacidades e fallbacks.
- `doc/README.md` deixou de ser cópia do README da raiz e virou o índice central da documentação.
- Licença declarada nos documentos alinhada ao arquivo `LICENSE` (MIT). O arquivo `LICENSE` não foi alterado.

### Removido

- Histórico de changelog, referências, comandos, decisões, pessoas e serviços do projeto anterior, que não se
  aplicam ao WinMcDock.

### Corrigido

- Dock (RF-011, 17/dez/2026): clicar em Rede fechava a Dock (0xc0000005 em `Radio::GetRadiosAsync`). Causa,
  reproduzida por teste: a sondagem de capacidades lê o rádio numa thread curta, antes de qualquer outro apartamento
  COM; o `CoUninitialize` dela era o último do processo e descarregava a DLL do WinRT, enquanto o windows-rs guardava
  a fábrica em cache; a leitura seguinte (painel Rede) usava um ponteiro solto. Agora `CoIncrementMTAUsage` (uma vez,
  na partida) mantém o COM carregado no processo todo, o que vale também para mídia, notificações e Wi-Fi.
- Barra principal (ADR-009, ADR-020, 17/dez/2026): depois de uma falha nativa (não um panic) a barra do Windows ficava
  oculta e sem Dock. Agora um filtro de exceção não tratada (`SetUnhandledExceptionFilter`) mostra as barras de novo,
  devolve o estado de ocultar automaticamente e solta a faixa reservada, sem trava, alocação nem log, e impede que as
  threads ainda vivas a ocultem de novo; o arquivo de estado continua para o reparo na próxima partida. Não cobre
  `abort`/fast-fail, estouro de pilha sem margem nem processo encerrado à força. Não provado ponta a ponta: o filtro
  não foi disparado num teste, porque mostraria a barra real do mantenedor.
- Prévias (RF-019, 17/dez/2026): app só com janelas minimizadas virava cartão compacto. O código recusava a miniatura
  de janela minimizada, mas o DWM desenha o último quadro dela no tamanho restaurado (medido nas 6 janelas minimizadas
  desta máquina, entre elas Chrome e WhatsApp: 69–239 faixas de cor; a PoC-22 já tinha visto). Agora ela ganha a
  miniatura ao vivo, como na barra do Windows. Janela visível já registrava; o caso "Chrome visível mostrou só o
  cartão de mídia" não foi reproduzido.
- Dock (17/dez/2026): o nome do item (tooltip) some ao clicar em Volume, Rede, Idioma ou na seta "^", para não ficar
  sob o painel ou a seta que o clique abre; volta na próxima troca de item sob o cursor. Os dois nomes vistos juntos
  depois da seta não foram reproduzidos; a origem do segundo (cópia da Dock ou a dica da própria barra do Windows)
  segue em aberto.
- Painéis da pílula (RF-011, 17/dez/2026): Esc devolvia o foco à barra oculta ou às Configurações rápidas, que estavam
  na frente depois da seta "^". Quando a janela da frente ao abrir está oculta ou fechada, o foco volta à última
  janela de app que esteve em primeiro plano, se ainda aberta e não minimizada; nos outros casos nada muda.
- Barra principal (ADR-020, 17/dez/2026): a barra do Windows voltava depois da seta "^" e de clicar em Rede (no log,
  Rede sempre veio 1,6–5 s depois da seta). Causa provável, não medida: ao fechar o painel de ícones ocultos o foco
  volta à barra oculta e o Explorer a reexibe depois do nosso último `SW_HIDE`; os painéis da pílula também podiam
  devolver o foco a essa barra oculta. Agora o hook de WinEvents que já existe oculta de novo, no `EVENT_OBJECT_SHOW`,
  qualquer barra que o Explorer reexibe enquanto o modo está ligado (menos enquanto a seta a segura até o painel ter
  foco); toda saída da seta oculta pelo estado do modo, não só quando ela mesma revelou a barra; só o Win+B revela a
  barra; e o foco nunca é devolvido a uma janela oculta. Motivo: o mantenedor via a barra nativa voltar sob a Dock.
- Dock (RF-011, 17/dez/2026): a seta "^" com a barra nativa oculta deixava a barra do Windows visível durante todo o
  painel de ícones ocultos. Agora ela aparece só do Win+B até o painel receber o foco (~100 ms medidos; antes ~265 ms
  até abrir e depois o tempo todo): o Enter sai quando a barra recebe o foco (evento, não pausa fixa de 250 ms; sem o
  foco em 1 s o Enter não é enviado, para não cair na janela do usuário) e a barra volta a ser oculta no foco do
  painel. Ocultar já no `EVENT_OBJECT_SHOW` fecha o painel; estacionar a barra fora da tela não adianta (o Explorer a
  reposiciona ao mostrar). Motivo: o mantenedor via a barra do Windows "bugar" sob a Dock.
- A Dock e as suas cópias saem da frente de um app em tela cheia no seu monitor e voltam quando ele sai, como a barra do Windows; só o monitor em tela cheia é afetado. Detecção sem timer: troca de janela em primeiro plano e `ABN_FULLSCREENAPP` das faixas AppBar; tela cheia = janela de outro processo (fora o Explorer) cobrindo o monitor inteiro, sem ser uma janela maximizada com barra de título. Por quê: o mantenedor abriu um vídeo de curso em tela cheia e a Dock ficou por cima.
- `config.json` salvo com BOM UTF-8 (Bloco de Notas, PowerShell 5.1) era tratado como corrompido e trocado pelo backup ou pelos padrões; o BOM agora é ignorado na leitura.
- Dock: relógio, data e glifos legíveis sobre qualquer papel de parede (branco, prata, azul, preto), em todo tema, predefinição, cor de fundo e opacidade de 20% a 100%. O contraste agora considera o material translúcido sobre o papel de parede (os extremos preto e branco), e não o material como se fosse opaco. Quando a cor do texto sozinha não basta, a Dock desenha um fundo discreto com o mínimo de opacidade necessário (`presentation/contrast.rs`): atrás do grupo de controles do sistema e do relógio (texto ≥ 4,5:1) e atrás de Pesquisa, Visão de Tarefas, divisores, indicadores e "Mostrar área de trabalho" (≥ 3:1). O botão Iniciar recebe o mesmo fundo, mas o logotipo azul tem cor fixa e o contraste dele não é garantido. Medido nos testes: com Grafite, Prata ou Sólido a 100% o fundo não é desenhado; no Modern Glass escuro (padrão) a 100% ele fica leve (alfa 95/255 atrás do relógio, 62/255 atrás dos glifos); a 20% fica bem visível (alfa até 155/255). A meta vale em repouso e com o realce de passar o mouse; o realce de clique, que é momentâneo, fica de fora. A data usa a cor principal quando a secundária não alcança 4,5:1. Por quê: o mantenedor relatou texto ilegível sobre papéis de parede claros e azuis.
- Central de Controle (Aparência, Ícones): a prévia da Dock passa a ser redesenhada quando os ícones restilizados chegam, em vez de ficar com o estilo antigo até a próxima mudança (verificado no código, ainda não no app real); o cartão Rounded mostra o ladrilho na cor do próprio app (como `icons/tile.rs` desenha); a nota do Minimal diz "itens do sistema sem ladrilho", pois os ícones de app mantêm o estilo escolhido. Por quê: auditoria da onda 4, a tela tem de mostrar o que a Dock faz.
- Dock: o clique num app em primeiro plano volta a minimizá-lo (o primeiro plano é lido na hora do clique, com o dono
  raiz da janela, e a minimização usa `SC_MINIMIZE`); antes dependia de um estado em cache que podia ficar sem o app.
- Dock: cores de texto, glifos, pontos e divisor seguem a luminância do fundo real (Prata, Azul, personalizado), com
  contraste mínimo de 4,5:1 no texto e 3:1 nos demais; antes seguiam só o tema e sumiam no fundo Prata.
- Dock: encerrar com o Control Center aberto passa a salvar a última página e o tamanho da janela.
- Dock: o Control Center aceita edição dos fixados (reordenar, remover, adicionar) sem que uma cópia antiga reverta
  uma mudança feita na própria Dock.

- Control Center: o idioma "Sistema" volta ao idioma de exibição do Windows ao vivo depois de escolher outro; antes ficava
  no idioma escolhido até reabrir a janela.

