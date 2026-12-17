# PRD — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Documento de Requisitos do Produto.** Descreve o **quê** e as metas; o **porquê** está em [BRIEFING](BRIEFING.md) e [PROJECT_CONTEXT](../PROJECT_CONTEXT.md); o **como** em [ARCHITECTURE](ARCHITECTURE.md), [STACK](STACK.md) e [DECISIONS](DECISIONS.md).
> **Estado:** nenhum requisito está implementado. Todo critério abaixo é futuro. Todo número de RNF é **meta preliminar, não medida**.
> **Precedência:** em divergência entre este PRD e um ADR aceito, o ADR prevalece até o PRD ser corrigido. Decisão fixa só muda com aval do mantenedor.
> **Independência:** o WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## Visão

**WinMcDock** é uma Dock desktop nativa, inspirada na Dock do macOS e adaptada ao Windows (Linux depois), com identidade visual própria. Ela reúne, em **um único container flutuante**, Menu Iniciar, Pesquisa, aplicativos fixados e em execução, indicadores, controles do sistema, relógio e data. Local-first, offline-first, sem conta e sem telemetria por padrão. Não é só um launcher: integra janelas, ícones reais, monitores e DPI.

Metas de engenharia: baixo consumo em repouso, animação fluida e estabilidade em uso contínuo.

## Personas

| Persona | Necessidade | Contexto de uso |
|---|---|---|
| **Produtivo de teclado e mouse** | Acesso rápido a aplicativos e janelas sem fricção | Muitas janelas abertas, alterna o dia todo |
| **Desenvolvedor** | Alternar entre editor, terminal, navegador e ferramentas | Vários monitores, DPI misto, sessões longas |
| **Entusiasta de personalização** | Controlar aparência e comportamento do desktop | Ajusta tema, tamanho, opacidade, vidro |
| **Minimalista** | Uma barra única, discreta, sem ruído | Prefere ocultar a barra nativa (opt-in) |
| **Apreciador do visual macOS** | Dock com magnificação e vidro em Windows | Valoriza fidelidade de animação e acabamento |
| **Usuário de Linux (futuro, Fase 7)** | Mesma experiência em X11/Wayland | Ambiente KDE Plasma ou GNOME |

## Requisitos funcionais

Prioridade (MoSCoW): **Deve** · **Deveria** · **Poderia** · **Pesquisa** (depende de PoC que prove viabilidade). Fase = fase do roadmap em que o requisito é entregue. PoCs estão em [PLATFORM-INTEGRATION](PLATFORM-INTEGRATION.md).

| ID | Nome | Prioridade | Fase | Depende de |
|---|---|---|---|---|
| RF-001 | Dock flutuante | Deve | 1–2 | PoC-01, PoC-03 |
| RF-002 | Interface unificada | Deve | 2 | RF-001 |
| RF-003 | Ícones reais dos aplicativos | Deve | 2–3 | PoC-05 |
| RF-004 | Gerenciamento de aplicativos | Deve | 3 | RF-003, RF-017, PoC-06 |
| RF-005 | Gerenciamento de janelas | Deve | 3 | PoC-06, PoC-07 |
| RF-006 | Dynamic Magnification | Deve | 2 | RF-001, PoC-02, PoC-03 |
| RF-007 | Indicadores de execução | Deve | 3 | RF-005 |
| RF-008 | Menu de contexto | Deve | 3 | RF-004, RF-005 |
| RF-009 | Drag and drop | Deveria | 5 | RF-004, RF-017 |
| RF-010 | Relógio e calendário | Deve (relógio/data) · Deveria (calendário) | 4 (relógio pode antecipar para 0.1.0) | — |
| RF-011 | Controles do sistema | Deveria | 4 | PoC-09, PoC-10 |
| RF-012 | Múltiplos monitores | Deveria (monitor principal + DPI = Deve já na Fase 1) | 5 | — |
| RF-013 | Auto-hide | Deveria | 5 | RF-012 |
| RF-014 | Inicialização com o Windows | Deveria | 5 | RF-017 |
| RF-015 | Personalização | Poderia | 5 | RF-017 |
| RF-016 | Gerenciamento da barra original do Windows | Poderia | 5 | PoC-12 |
| RF-017 | Persistência local | Deve | 3 (schema e loader na Fase 1) | — |
| RF-018 | Notificações e badges | Pesquisa | pós-Fase 6 | PoC-11 |
| RF-019 | Pré-visualização de janelas | Poderia | 5+ | PoC-13 |
| RF-020 | Launcher de aplicativos | Poderia | pós-0.1.0 | RF-003 |
| RF-021 | Normalização visual de ícones (Native, Rounded, Glass) | Deve (Native, Rounded) · Pesquisa (Glass) | 2–3 | RF-003, PoC-05 |
| RF-022 | Capacidades de plataforma e fallback | Deve | 1 (Windows) · 7 (Linux) | — |
| RF-023 | Suporte a Linux | Deveria | 7 | RF-022, PoC-15..18 |
| RF-024 | Distribuição via GitHub Releases | Deve (Windows ZIP) · Deveria (demais) | 6 (Windows) · 7 (Linux) | ADR-011, ADR-014 |
| RF-025 | Mostrar área de trabalho (Show Desktop) | Deve (0.1.0, Windows) · Deveria (Linux) | 4 (antecipado para 0.1.0) · 7 (Linux) | RF-002, RF-022, PoC-19 |
| RF-027 | Mídia em reprodução (GSMTC) | Deveria | 4/5 | PoC-20 (viável sem pacote) |
| RF-033 | Ilha (pílula no topo: mídia, aviso de volume, avisos recentes) | Deveria | 5 | RF-027, RF-011, PoC-11, PoC-20 |
| RF-034 | Atualização pelo próprio app (iniciada pelo usuário) | Deveria | 0.1.0, se o ADR-019 for aceito | RF-024, ADR-019 |
| RF-036 | Teclado e leitor de tela na Dock (modo de foco, UI Automation, alto contraste) | Deve | 0.1.0 (aprovado em 17/dez/2026) | RNF-011, ADR-022 |
| RF-037 | Temas da Dock (galeria, Especiais, "Personalizar este tema") | Deveria | 0.1.0 (pedido do mantenedor em 17/dez/2026) | RNF-011 |

Nota por plataforma: RF-016 é exclusivo do Windows (painéis do KDE e do GNOME estão fora de escopo). RF-011, RF-018 e RF-019 variam por plataforma; a matriz Suportado / Degradado / Indisponível fica em [PLATFORM-INTEGRATION](PLATFORM-INTEGRATION.md).

### RF-001 — Dock flutuante

A aplicação apresenta uma barra horizontal flutuante, posicionada inicialmente na região inferior central da tela. A largura é dinâmica: ajusta-se à quantidade de aplicativos e controles.

Nota por plataforma: no Windows, janela topmost, fora da Alt+Tab e da barra, sem roubar foco (PoC-01), com click-through na área transparente (PoC-03). No Linux, depende de X11 ou Wayland (PoC-15..17).

Critérios de aceite:
- DADO uma sessão com um monitor, QUANDO a Dock iniciar, ENTÃO ela aparece centralizada na borda inferior, com a distância `dock.offset.bottom` da borda.
- DADO que aplicativos são adicionados ou removidos, QUANDO a lista mudar, ENTÃO a largura se ajusta sem cortar nem sobrepor ícones.
- DADO a Dock visível, QUANDO o usuário clicar na área transparente acima dela, ENTÃO o clique chega à janela de trás.

### RF-002 — Interface unificada

A Dock integra, em **um único container visual**: Menu Iniciar, Pesquisa, aplicativos fixados, aplicativos em execução, indicadores de atividade, controles do sistema, relógio e data. Não há containers visualmente independentes; a separação entre áreas é interna (espaçamento ou divisor discreto). Não existe barra separada para a bandeja.

Critérios de aceite:
- DADO a Dock com todos os grupos, QUANDO renderizada, ENTÃO existe um único container e a ordem é: Menu Iniciar, Pesquisa, fixados, em execução, divisor, controles do sistema, relógio e data.
- DADO controles do sistema habilitados, QUANDO exibidos, ENTÃO ficam dentro do mesmo container dos aplicativos.

### RF-003 — Ícones reais dos aplicativos

Usa os ícones reais dos aplicativos instalados. Não usa emojis, caracteres Unicode nem ícones genéricos como representação definitiva. Inclui extração, redimensionamento, cache e fallback.

Nota por plataforma: Windows via Shell (PoC-05, inclui apps empacotados e DPI); Linux via Desktop Entry e Icon Theme (PoC-18).

Critérios de aceite:
- DADO um aplicativo instalado, QUANDO exibido na Dock, ENTÃO mostra o ícone real, nítido no DPI do monitor.
- DADO um aplicativo cujo ícone não pôde ser extraído, QUANDO exibido, ENTÃO mostra um ícone de fallback próprio e registra o evento no log.
- DADO um ícone já carregado, QUANDO reaberto o aplicativo, ENTÃO o ícone vem do cache sem nova extração.

### RF-004 — Gerenciamento de aplicativos

Permite abrir, fixar, desafixar, reorganizar, identificar os em execução, alternar entre aplicativos e agrupar janelas do mesmo aplicativo quando possível.

Critérios de aceite:
- DADO um aplicativo fixado fechado, QUANDO o usuário clicar nele, ENTÃO o aplicativo é iniciado sem bloquear a Dock.
- DADO um aplicativo em execução não fixado, QUANDO o usuário o fixar, ENTÃO ele permanece após o fechamento e após reiniciar a Dock.
- DADO um aplicativo com várias janelas, QUANDO exibido, ENTÃO aparece como um único item agrupado (quando a identidade do aplicativo for resolvida, PoC-06).

### RF-005 — Gerenciamento de janelas

Conforme as capacidades das APIs: focar, restaurar minimizadas, minimizar, alternar entre janelas de um aplicativo e exibir informações das janelas disponíveis. Considera as restrições de foreground do Windows (PoC-07).

Critérios de aceite:
- DADO um aplicativo com janela minimizada, QUANDO o usuário clicar no ícone, ENTÃO a janela é restaurada e recebe foco ou, se o sistema impedir, o item sinaliza atenção (Attention) em vez de falhar em silêncio.
- DADO um aplicativo com janela em primeiro plano, QUANDO clicado, ENTÃO a ação segue o comportamento definido (minimizar ou alternar), documentado no DESIGN.

Minimizar no ícone (paridade com a Dock do macOS, aprovada pelo mantenedor em 17/dez/2026; PoC-22): ao minimizar ou restaurar pela Dock, a janela encolhe até o ícone e volta dele (Janelas → "Efeito ao minimizar", `windows.minimize_effect`: Nenhum ou Escala, padrão Escala). O Windows não aceita o ícone como alvo da própria animação, então o efeito é da Dock (miniatura DWM numa janela própria) e vale só para ações da Dock; minimizar pela barra de título mantém a animação do Windows. Opcional, "Janelas minimizadas na Dock" (`windows.minimized_section`, padrão desligado, como no macOS) mostra cada janela minimizada como miniatura ao vivo antes da Lixeira.

- DADO o efeito Escala e uma janela em primeiro plano, QUANDO o clique na Dock a minimizar, ENTÃO a miniatura da janela vai até o ícone do app em cerca de 250 ms e some.
- DADO uma janela minimizada, QUANDO o clique na Dock a restaurar, ENTÃO a miniatura sai do ícone até o lugar da janela, e só então a janela volta e recebe o foco.
- DADO movimento reduzido (Windows ou Animações) ou o efeito Nenhum, QUANDO a Dock minimizar ou restaurar, ENTÃO a ação é imediata, sem efeito.
- DADO a seção ligada, QUANDO uma janela for minimizada por qualquer meio, ENTÃO ela aparece antes da Lixeira, depois de um divisor; restaurada ou fechada, ela sai; o clique nela restaura a janela.

### RF-006 — Dynamic Magnification

Ampliação progressiva dos ícones: o ícone próximo ao cursor aumenta e influencia proporcionalmente os vizinhos. Considera distância horizontal, interpolação, escala progressiva, transições suaves, reposicionamento dos adjacentes, prevenção de sobreposição e estabilidade das áreas interativas.

Critérios de aceite:
- DADO o cursor sobre a Dock, QUANDO se mover horizontalmente, ENTÃO a escala varia de forma contínua até `icon.scale.max` no ícone mais próximo, decaindo nos vizinhos.
- DADO a magnificação ativa, QUANDO os ícones crescem, ENTÃO não há sobreposição e o alvo de clique não "pula" sob o cursor.
- DADO o cursor fora da Dock, QUANDO o movimento terminar, ENTÃO a renderização contínua para (RNF-004).

### RF-007 — Indicadores de execução

Indicadores discretos abaixo dos aplicativos em execução, refletindo informações reais do sistema. Não simula estados de execução.

Critérios de aceite:
- DADO um aplicativo com janela aberta, QUANDO exibido, ENTÃO mostra o indicador (`indicator.size`).
- DADO que o aplicativo é encerrado, QUANDO a janela desaparecer, ENTÃO o indicador some sem reiniciar a Dock.

### RF-008 — Menu de contexto

Menus associados aos aplicativos: abrir, fixar, desafixar, abrir nova instância (quando aplicável), selecionar uma janela, fechar janela de forma segura, acessar propriedades ou configurações relacionadas.

Critérios de aceite:
- DADO um aplicativo na Dock, QUANDO o usuário abrir o menu de contexto, ENTÃO só aparecem as ações aplicáveis ao estado (ex.: "Desafixar" só para fixados).
- DADO a ação de fechar janela, QUANDO acionada, ENTÃO é enviado um pedido de fechamento da janela, nunca encerramento forçado de processo.

Paridade com a Dock do macOS (aprovada pelo mantenedor em 17/dez/2026): o menu de um app lista as janelas abertas pelo título (o clique traz a janela para a frente); traz "Abrir ao iniciar" (caixa de seleção; valor por usuário em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` apontando para o exe do app; oculto para apps empacotados, sem caminho documentado), "Mostrar no Explorer" (`SHOpenFolderAndSelectItems`; oculto para apps empacotados) e "Sair" (pedido de fechamento a todas as janelas do app, `WM_CLOSE`; substitui "Fechar janela/Fechar todas as janelas"). Com Shift pressionado ao abrir o menu aparece "Forçar saída…", que só age depois de uma confirmação num segundo menu ("Forçar saída de X?" → "Forçar saída" / "Cancelar") e usa `TerminateProcess` nos processos donos das janelas, do mesmo usuário e sem admin; nunca no próprio WinMcDock, em processos críticos (`IsProcessCritical`) nem nos hospedeiros do shell (Explorer, DWM, ApplicationFrameHost e afins). Janela minimizada na seção própria: "Restaurar" e "Fechar".

- DADO um app em execução, QUANDO o menu abrir, ENTÃO cada janela aparece pelo título e o clique ativa aquela janela.
- DADO um app de exe, QUANDO o usuário marcar "Abrir ao iniciar", ENTÃO passa a existir um valor em `HKCU\...\Run` que inicia esse exe; desmarcar remove os valores do usuário que o iniciam (o `WinMcDock` da própria Dock nunca é tocado).
- DADO o Shift solto, QUANDO o menu abrir, ENTÃO "Forçar saída…" não aparece; com Shift, só encerra após a confirmação.

### RF-009 — Drag and drop

Reorganiza aplicativos fixados por arrastar e soltar e persiste a ordem.

Manipulação direta na própria barra (pedido do mantenedor, 16/dez/2026): arrastar para os lados reordena, arrastar para cima e para fora desafixa (some com um esmaecimento curto, sem efeito de "puf"; instantâneo com redução de movimento), e soltar um `.exe`, um `.lnk` ou um app do Iniciar vindo do Explorer fixa o app na posição do soltar (alvo OLE). Alternativa de teclado: "Mover para a esquerda" / "Mover para a direita" no menu de contexto. Ampliação (17/dez/2026): o arraste começa após ~4 px (abaixo disso é clique); o índice de soltura usa a posição do cursor contra os centros do layout ampliado; Iniciar e Pesquisa ficam fixos; um app em execução arrastado para a zona dos fixados é fixado ali, e dentro da zona de execução volta ao lugar (ordem de abertura); um fixado solto sobre a Lixeira é desafixado; arquivos e pastas do Explorer soltos sobre a Lixeira vão para a Lixeira (`IFileOperation` com reciclagem, nunca exclusão definitiva). Na primeira execução, os fixados vêm da barra nativa (`.lnk` de `User Pinned\TaskBar`, ordem por data de criação) quando existirem.

Critérios de aceite:
- DADO fixados na Dock, QUANDO o usuário arrastar um item para outra posição, ENTÃO a ordem muda com animação e o estado `Dragging` é visível.
- DADO a ordem alterada, QUANDO a Dock reiniciar, ENTÃO a ordem é a escolhida.
- DADO um fixado, QUANDO o usuário o arrastar para cima, para fora da barra, e soltar, ENTÃO ele é desafixado (continua visível como em execução se tiver janelas).
- DADO um `.exe`, `.lnk` ou app do Iniciar arrastado do Explorer, QUANDO for solto sobre a Dock, ENTÃO é fixado naquela posição e a ordem persiste.
- DADO o menu de contexto de um fixado, QUANDO o usuário escolher "Mover para a esquerda/direita", ENTÃO a ordem muda sem mouse de arraste.
- DADO um app em execução não fixado, QUANDO o usuário o arrastar para entre os fixados e soltar, ENTÃO ele é fixado naquela posição.
- DADO arquivos arrastados do Explorer, QUANDO forem soltos sobre a Lixeira da Dock, ENTÃO vão para a Lixeira do Windows (podem ser restaurados) e a Lixeira fica destacada durante o arraste.
- DADO arquivos ou pastas (não apps) arrastados do Explorer, QUANDO passarem sobre o ícone de um app (fixado ou em execução), ENTÃO o ícone fica destacado, e ao soltar os itens abrem com esse app (exe: caminhos como argumentos via `ShellExecuteEx`; app empacotado: `IApplicationActivationManager::ActivateForFile`, só para os tipos que ele declara). Entre ícones nada acontece; um app arrastado continua sendo fixado; a Lixeira mantém o comportamento próprio; janela minimizada não aceita soltura.

### RF-010 — Relógio e calendário

Exibe horário e data reais do sistema, respeitando as configurações regionais. Interagir com a região abre um calendário (calendário = Deveria).

Critérios de aceite:
- DADO configuração regional do usuário, QUANDO a Dock exibir hora e data, ENTÃO o formato segue essa configuração.
- DADO o relógio visível, QUANDO a hora mudar, ENTÃO a atualização ocorre sem timer de alta frequência (RNF-017).
- DADO o calendário habilitado, QUANDO o usuário clicar no relógio, ENTÃO o calendário abre e fecha sem roubar o foco do aplicativo ativo de forma indevida.

### RF-011 — Controles do sistema

Planeja: volume, dispositivo de saída de áudio, rede, idioma do teclado, microfone, bateria (quando disponível), aplicativos em segundo plano e notificações (quando viável). Diferencia controles próprios do WinMcDock da bandeja nativa do Explorer; **não presume** que ícones e notificações da bandeja possam ser replicados por API pública (PoC-14).

Nota por plataforma: trocar o dispositivo de áudio padrão não tem API pública documentada no Windows (PoC-09). Por decisão do mantenedor (ADR-021, 17/dez/2026), a Dock usa `IPolicyConfig` atrás de capacidade e abre a configuração de som quando ele falta ou falha.

Painéis próprios (ADR-021): clique em volume, rede ou idioma abre um painel da Dock logo acima do segmento (especificação visual em [DESIGN](DESIGN.md) §18).

Critérios de aceite:
- DADO um controle suportado (ex.: volume), QUANDO o usuário o alterar, ENTÃO o estado do sistema muda e a Dock reflete mudanças externas.
- DADO um controle indisponível na plataforma ou sem hardware (ex.: bateria em desktop), QUANDO a Dock iniciar, ENTÃO o controle não é exibido (RF-022).
- DADO o volume ou o mudo alterado (roda do mouse sobre o volume ou mudança externa), QUANDO a mudança chegar, ENTÃO um aviso de volume (HUD) aparece acima do item de volume com símbolo (mudo/baixo/médio/alto), barra de nível e "N%", no tema atual, sem roubar o foco.
- DADO o HUD visível, QUANDO passarem cerca de 1,4 s sem nova mudança, ENTÃO ele some por um timer único (zero CPU em repouso); com redução de movimento, aparece e some sem esmaecer.
- DADO a primeira leitura do volume na inicialização, QUANDO a Dock iniciar, ENTÃO o HUD não aparece.
- DADO um clique em volume, rede ou idioma na pílula, QUANDO o painel abrir, ENTÃO ele aparece centrado acima do segmento, dentro da área de trabalho, na Dock principal ou na cópia do outro monitor; um novo clique no segmento, clique fora, Esc ou a troca de app o fecham.
- DADO o painel de volume, QUANDO o usuário clicar num dispositivo de saída, ENTÃO ele vira o padrão do Windows; se a troca falhar ou a capacidade faltar, abre a configuração de som.
- DADO o painel de rede, QUANDO o usuário clicar numa rede com perfil salvo, ENTÃO a Dock conecta; sem perfil ou com senha, abre a lista de redes do Windows (a Dock não pede senha).
- DADO o painel de idioma, QUANDO o usuário escolher um idioma, ENTÃO a janela que estava em primeiro plano recebe o pedido de troca e volta ao primeiro plano.

### RF-012 — Múltiplos monitores

Identifica monitores e suas configurações. Futuro: Dock no principal, em todos, em um selecionado e configurações por monitor. Considera DPI, escala, resolução, coordenadas negativas, mudança de resolução e conexão/desconexão. Monitor principal + DPI = Deve já na Fase 1.

Critérios de aceite:
- DADO DPI diferente por monitor, QUANDO a Dock estiver em qualquer um, ENTÃO tamanhos físicos respeitam a escala do monitor.
- DADO que o monitor da Dock é desconectado, QUANDO o sistema notificar, ENTÃO a Dock se reposiciona no monitor principal sem travar nem sair da área visível.

### RF-013 — Auto-hide

Ocultação automática com modos: sempre visível, ocultação automática, exibição ao aproximar o cursor da borda, ocultação durante tela cheia e ocultação inteligente.

Critérios de aceite:
- DADO o modo automático, QUANDO o cursor sair da região da Dock, ENTÃO ela se oculta com transição e QUANDO o cursor tocar a borda, ENTÃO reaparece.
- DADO um aplicativo em tela cheia, QUANDO ativo e o modo habilitado, ENTÃO a Dock não cobre o conteúdo.
- DADO "Ocultar e mostrar a Dock automaticamente" ligado (`behavior.auto_hide`, padrão desligado; Geral), QUANDO o cursor sair da Dock, ENTÃO ela desliza para fora depois de `behavior.auto_hide_hide_delay_ms` (padrão 500 ms) e QUANDO o cursor encostar na borda de baixo daquele monitor por `behavior.auto_hide_show_delay_ms` (padrão 200 ms), ENTÃO ela volta. Cada monitor com Dock se oculta por conta própria.
- DADO a ocultação automática ligada, QUANDO o Control Center, um menu de contexto, um painel da bandeja, a prévia de janelas, um arraste, a animação de abertura de um app ou o modo de foco por teclado estiver ativo, ENTÃO a Dock fica visível (e reaparece se estava oculta) e só se oculta depois que isso acabar.
- DADO a barra principal ligada (RF-016) e a ocultação automática ligada, QUANDO a Dock estiver visível ou oculta, ENTÃO nenhuma faixa de AppBar é reservada (janelas maximizadas usam a tela inteira, como no macOS) e a barra nativa continua oculta; QUANDO a ocultação for desligada, ENTÃO a faixa volta a ser reservada.
- DADO a Dock oculta ou parada, QUANDO nada acontecer, ENTÃO nenhum timer roda: só há frames durante o deslize e um timer único enquanto um atraso está pendente (ADR-007). A borda é detectada pela própria janela da Dock (faixa invisível de 2 px), sem hook global nem leitura periódica do cursor.

### RF-014 — Inicialização com o Windows

Inicialização automática opcional, reversível, sem privilégios administrativos desnecessários. Windows: valor por usuário em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Linux: XDG Autostart.

Critérios de aceite:
- DADO a opção desligada (padrão), QUANDO o usuário fizer logon, ENTÃO a Dock não inicia por conta própria.
- DADO a opção ligada e depois desligada, QUANDO desligada, ENTÃO a entrada de inicialização é removida por completo.

### RF-015 — Personalização

Painel de configurações para: tamanho dos ícones, espaçamento, altura, opacidade, intensidade do vidro, ampliação, velocidade das animações, tema (Dark, Light, System, Adaptive Glass), posição, monitor, inicialização automática e comportamento de ocultação. Inclui a tela "Sobre" (atribuição de licenças, ADR-003).

Critérios de aceite:
- DADO um valor alterado no painel, QUANDO aplicado, ENTÃO a Dock reflete a mudança sem reiniciar e o valor é persistido.
- DADO um valor fora da faixa permitida, QUANDO informado, ENTÃO é rejeitado ou ajustado ao limite e o usuário é informado.

### RF-016 — Gerenciamento da barra original do Windows

Modo **opcional e reversível** de ocultar a barra nativa. A Dock funciona inicialmente em coexistência. Nunca encerra o Explorer, nunca modifica arquivos do sistema de forma permanente nem substitui componentes críticos. Exige restauração, recuperação após falhas e tolerância a atualizações (PoC-12, ADR-009). Exclusivo do Windows.

Critérios de aceite:
- DADO a ocultação ativada, QUANDO a Dock sair normalmente, ENTÃO a barra nativa é restaurada.
- DADO a ocultação ativada, QUANDO a Dock falhar de forma inesperada, ENTÃO a barra nativa não permanece oculta após o próximo início ou por mecanismo de recuperação definido na PoC-12.
- DADO o Explorer reiniciar (`TaskbarCreated`), QUANDO ocorrer, ENTÃO o estado desejado é reaplicado ou a barra é restaurada, sem estado inconsistente.
- DADO a opção "Usar a WinMcDock como barra principal" desligada pelo usuário (o padrão é ligada desde 17/dez/2026, ADR-020), QUANDO a Dock rodar, ENTÃO nenhuma preferência da barra nativa é alterada.
- DADO a opção ligada, QUANDO a Dock iniciar, ENTÃO a barra nativa some em todos os monitores, a Dock ocupa a borda inferior do monitor principal como AppBar e janelas maximizadas param acima dela (ADR-020).
- DADO a opção ligada, QUANDO o usuário a desligar, a Dock sair, entrar em panic ou a sessão terminar (`WM_ENDSESSION`), ENTÃO a faixa da AppBar é liberada e a barra volta ao estado original (inclusive a preferência de auto-hide), verificado antes de concluir.
- DADO um encerramento forçado ou queda de energia com a barra oculta, QUANDO a Dock iniciar de novo ou o usuário rodar `windock.exe --restore-taskbar`, ENTÃO a barra volta ao estado gravado no arquivo de estado e o arquivo é apagado. Até lá a barra principal fica oculta (medido na PoC-12; ver ADR-020).
- DADO a desinstalação, QUANDO o desinstalador rodar, ENTÃO ele chama `windock.exe --restore-taskbar` antes de remover os arquivos.

Nota (16/dez/2026): PoC-12 executada, com resultado na seção 6.1 da [PLATFORM-INTEGRATION](PLATFORM-INTEGRATION.md). Código em `platform/windows/taskbar/mod.rs` e `appbar/mod.rs`, ainda não ligado.

### RF-017 — Persistência local

Persiste localmente: aplicativos fixados, ordem, preferências visuais, preferências de monitor, comportamento da Dock e configuração de inicialização. Schema versionado, gravação atômica e recuperação (ADR-005). Local dos arquivos em [ARCHITECTURE](ARCHITECTURE.md).

Critérios de aceite:
- DADO uma alteração de configuração, QUANDO gravada, ENTÃO a gravação é atômica e mantém um backup da versão anterior.
- DADO uma configuração corrompida, QUANDO a Dock iniciar, ENTÃO ela usa o backup ou os padrões, informa o fato no log e não falha.
- DADO uma configuração de versão antiga, QUANDO carregada, ENTÃO é migrada para o schema atual sem perda.

### RF-018 — Notificações e badges

Indicadores de notificação em aplicativos **somente** quando houver mecanismo documentado e acessível. Nunca inventa contadores nem simula notificações. Viabilidade incerta no Windows (PoC-11).

Critérios de aceite:
- DADO que a PoC-11 não comprova viabilidade, QUANDO a fase chegar, ENTÃO o requisito é encerrado como inviável, registrado em ADR, e nenhum contador é exibido.
- DADO que for viável, QUANDO houver notificação real, ENTÃO o badge reflete o valor real e some ao ser lida.

### RF-019 — Pré-visualização de janelas

Miniaturas das janelas dos aplicativos em execução, usando mecanismos nativos quando disponíveis (PoC-13).

Critérios de aceite:
- DADO um aplicativo com janelas abertas, QUANDO o usuário mantiver o cursor sobre ele, ENTÃO aparecem miniaturas das janelas reais.
- DADO janela minimizada sem miniatura disponível, QUANDO exibida, ENTÃO mostra ícone e título como fallback.

Estado (17/dez/2026): implementado no Windows, antecipado a pedido do mantenedor. Popup layered com miniaturas DWM ao vivo (PoC-13), até 4 cartões com título e ×, clique ativa a janela, botões de mídia para o app da sessão GSMTC, atraso configurável (`windows.preview_delay_ms`). Hover e clique com mouse real: NÃO PROVADO.

### RF-020 — Launcher de aplicativos

Interface de pesquisa e acesso aos aplicativos instalados, inspirada no Launchpad do macOS e adaptada ao sistema. Não é obrigatória para a primeira versão.

Critérios de aceite:
- DADO o launcher aberto, QUANDO o usuário digitar parte do nome, ENTÃO a lista filtra os aplicativos instalados.
- DADO um resultado selecionado, QUANDO confirmado, ENTÃO o aplicativo é iniciado e o launcher fecha.

### RF-021 — Normalização visual de ícones (Native, Rounded, Glass)

Sistema de normalização que padroniza dimensões, alinhamento, preenchimento, margens internas e arredondamento, preservando a identidade de cada aplicativo. Estilos: **Native** (original), **Rounded** (padrão proposto; squircle com padding adaptativo) e **Glass** (opcional, translúcido; depende de validação, ADR-015). Processa no carregamento, com cache; nunca reprocessa durante animações.

Critérios de aceite:
- DADO o estilo Rounded, QUANDO um ícone com margem transparente for carregado, ENTÃO é enquadrado com padding adaptativo sem distorcer nem cortar o logotipo.
- DADO a magnificação em andamento, QUANDO os ícones animam, ENTÃO nenhuma normalização é executada nesse intervalo.
- DADO a troca de estilo, QUANDO aplicada, ENTÃO os ícones são regenerados uma vez por (app, estilo, tamanho, tema) e reaproveitados do cache.

### RF-022 — Capacidades de plataforma e fallback

A UI só oferece o que a plataforma suporta; o que não é suportado degrada sem quebrar. Cada recurso tem estado Suportado, Degradado ou Indisponível por plataforma e ambiente (ADR-004).

Critérios de aceite:
- DADO um recurso Indisponível, QUANDO a Dock iniciar, ENTÃO o controle correspondente não é exibido e nenhuma ação falha em silêncio.
- DADO um recurso Degradado (ex.: sem backdrop blur), QUANDO ativo, ENTÃO o fallback visual consistente é usado e o painel indica a limitação.

### RF-023 — Suporte a Linux

Suporte a X11 e Wayland, com KDE Plasma e GNOME avaliados. Não presume equivalência com o Windows; GNOME/Wayland pode resultar em suporte degradado (PoC-17). Não é implementado antes da Fase 7.

Critérios de aceite:
- DADO um ambiente X11 suportado, QUANDO a Dock iniciar, ENTÃO exibe a janela como dock, lista janelas e ativa uma delas (PoC-15).
- DADO um ambiente com limites (ex.: GNOME/Wayland), QUANDO a Dock iniciar, ENTÃO oferece o que for possível e declara o que não for, conforme a matriz de compatibilidade.

### RF-024 — Distribuição via GitHub Releases

Windows: instalador EXE e ZIP portátil (x64; ARM64 futuramente). Linux: AppImage, DEB e RPM (x64; ARM64 futuramente). Pipeline com GitHub Actions por plataforma, `SHA256SUMS` por artefato e versionamento semântico (ADR-011, ADR-014). Nada é publicado antes da Fase 6. Se o ADR-019 for aceito, cada release do Windows publica também o `windock.exe` cru, coberto pelo `SHA256SUMS`, para a atualização pelo próprio app (RF-034).

Critérios de aceite:
- DADO uma tag `vX.Y.Z`, QUANDO a pipeline rodar, ENTÃO gera os artefatos do alvo e um rascunho de release revisado pelo mantenedor antes de publicar.
- DADO um artefato publicado, QUANDO baixado, ENTÃO seu SHA-256 confere com o `SHA256SUMS` da release.

### RF-025 — Mostrar área de trabalho (Show Desktop)

Botão na extremidade direita da Dock, depois do relógio e da data e separado por um divisor vertical discreto, com o mesmo efeito do botão "Mostrar área de trabalho" da barra nativa do Windows: o primeiro clique mostra a área de trabalho sem encerrar aplicativos e o segundo restaura as janelas como o Windows restauraria. Windows: `IShellDispatch4::ToggleDesktop` (API pública do Shell), atrás da trait `DesktopToggle` do adapter. Ativável e desativável no Control Center (Sistema), com a preferência persistida (`behavior.show_desktop_button`, padrão ligado). Prioridade do mantenedor para a 0.1.0 (17/dez/2026).

Nota por plataforma: no Linux, `_NET_SHOWING_DESKTOP` (EWMH) cobre X11 e KDE; em GNOME/Wayland pode não haver equivalente, e então a capacidade fica Indisponível e o botão não aparece (RF-022).

Critérios de aceite:
- DADO janelas abertas, QUANDO o usuário clicar no botão, ENTÃO a área de trabalho aparece e nenhum aplicativo é encerrado.
- DADO a área de trabalho mostrada pelo botão, QUANDO o usuário clicar de novo, ENTÃO as janelas voltam ao estado anterior, como no botão nativo.
- DADO o botão acionado, QUANDO a área de trabalho estiver visível, ENTÃO a Dock continua visível e interativa e não rouba o foco de forma indevida (PoC-19).
- DADO o botão, QUANDO o ponteiro passar por ele, ENTÃO há realce de hover e tooltip "Mostrar área de trabalho"; o botão tem nome acessível e é acionável por teclado.
- DADO o recurso desativado no Control Center, QUANDO a Dock redesenhar, ENTÃO o botão e seu divisor somem, e a escolha persiste após reiniciar.
- DADO DPI diferente ou vários monitores, QUANDO o botão for desenhado, ENTÃO respeita os tokens em DIP e a escala do monitor da Dock.

### RF-027 — Mídia em reprodução

O app de mídia em execução (app, faixa, artista, capa, posição) aparece na WinMcDock, com os comandos tocar/pausar, anterior e próxima. Windows: `GlobalSystemMediaTransportControlsSessionManager` (WinRT), seguido por eventos e sem polling. A PoC-20 (16/dez/2026) provou que funciona num `.exe` sem pacote. Origem: análise do Doca, [COMPETITIVE-ANALYSIS](COMPETITIVE-ANALYSIS.md) §10. Nome, faixa e capa nunca vão para log.

Critérios de aceite:
- DADO um app tocando mídia, QUANDO a faixa, o estado ou a posição mudarem, ENTÃO a WinMcDock atualiza por evento do GSMTC, sem polling, e descarta instantâneos repetidos.
- DADO a posição informada pelo app, QUANDO o cartão estiver aberto e tocando, ENTÃO a posição é extrapolada pelo relógio a partir de `LastUpdatedTime`, limitada à duração, com atualização de no máximo 4 Hz e só enquanto o cartão está aberto.
- DADO uma capa, QUANDO ela for carregada, ENTÃO é decodificada em memória (WinRT `BitmapDecoder`), reduzida ao tamanho de exibição e nunca gravada em disco nem em log; capa acima de 8 MiB é recusada.
- DADO os botões anterior, tocar/pausar e próxima, QUANDO o usuário clicar, ENTÃO o comando vai para a sessão atual numa thread de trabalho, sem travar a interface; recusa do app só gera aviso no log.
- DADO o log, QUANDO houver mídia, ENTÃO nele aparecem só comprimentos e estados, nunca título, artista nem app.

### RF-033 — Ilha

Pílula discreta no topo da tela, numa janela própria em camada (como a Dock), que aparece só por evento e não gasta CPU parada. Recolhida, mostra a mídia (RF-027). Ao passar o ponteiro, expande para um cartão com controles. Também pode mostrar o aviso de volume (RF-011) e os avisos recentes do Windows: a leitura deles funcionou sem pacote nesta máquina (PoC-11, 16/dez/2026), mas falta provar numa máquina com o acesso desligado. Não rouba o foco, usa sempre um material escuro próprio (pedido do mantenedor, DESIGN §17), segue a redução de movimento e é desativável no Control Center. Pedido do mantenedor (16/dez/2026), inspirado no Doca ([COMPETITIVE-ANALYSIS](COMPETITIVE-ANALYSIS.md) §10). O nome de produto não usa o termo da Apple.

Critérios de aceite:
- DADO uma sessão de mídia ativa e `island.enabled` e `island.show_media` ligados (padrão), QUANDO a WinMcDock iniciar, ENTÃO a pílula aparece no topo e ao centro da área de trabalho do monitor principal, com capa, título com reticências e um glifo de nível de 5 barras.
- DADO nenhuma sessão de mídia, ou a Ilha desligada no Control Center, QUANDO isso acontecer, ENTÃO a janela some por completo; religar volta a mostrar sem reiniciar.
- DADO o ponteiro sobre a pílula por cerca de 250 ms (ou um clique), QUANDO o tempo passar, ENTÃO ela expande para o cartão com capa, nome do app, título, artista, barra de progresso com tempos e os botões anterior, tocar/pausar e próxima; uma passada rápida não expande.
- DADO o cartão aberto, QUANDO o ponteiro sair por cerca de 600 ms, ENTÃO ele recolhe; voltar antes disso cancela.
- DADO a redução de movimento ativa (sistema ou Control Center), QUANDO expandir ou recolher, ENTÃO a troca é instantânea; sem ela, a transição dura cerca de 200 ms.
- DADO um clique na Ilha, QUANDO ele acontecer, ENTÃO o foco do app em primeiro plano não muda; a área fora da pílula ou do cartão é transparente e deixa o clique passar.
- DADO qualquer tema, QUANDO a Ilha for desenhada, ENTÃO usa o material escuro próprio (DESIGN §17, pedido do mantenedor); DADO a escala do monitor principal mudar, ENTÃO redesenha na nova DPI.
- DADO mídia tocando, a Ilha visível e a redução de movimento desligada, QUANDO a pílula for desenhada, ENTÃO as barras de nível se movem a cerca de 15 fps, guiadas pelo pico do dispositivo de saída padrão (`IAudioMeterInformation::GetPeakValue`, sem captura nem gravação de áudio) ou, sem medidor, por um movimento sintético suave; nada de áudio é guardado nem vai para log.
- DADO mídia pausada, parada, Ilha oculta ou redução de movimento ligada, QUANDO isso acontecer, ENTÃO as barras ficam estáticas e não há timer: só eventos do GSMTC redesenham.
- DADO `island.show_notifications` ligado (padrão) e o acesso às notificações permitido, QUANDO chegar um aviso novo, ENTÃO uma linha "App · título" aparece na pílula acima da mídia por cerca de 3 s e some; avisos já existentes ao iniciar não reaparecem; vários avisos na mesma leitura viram o mais recente + "+N". A leitura é a cada 5 s numa thread própria (exceção ao ADR-007) e para de vez com a opção desligada ou a Ilha desligada.
- DADO o cartão aberto com avisos, QUANDO for desenhado, ENTÃO mostra o último aviso num chip com ponto âmbar e botão de abrir o app (só com AUMID conhecido) e o rodapé "Avisos recentes · N" com o botão "Ver", que abre a central de notificações.
- DADO um app em tela cheia, apresentação ou jogo D3D em tela cheia (`SHQueryUserNotificationState`), QUANDO detectado na leitura de avisos, ENTÃO a Ilha some, nada anima e nenhum aviso entra; depois disso, os avisos chegados no intervalo não são repetidos.
- DADO `island.always_show` ligado, QUANDO não houver mídia nem aviso, ENTÃO a cápsula vazia continua à mostra.
- DADO `island.show_mic` ligado (padrão) e um app começando a usar o microfone, QUANDO isso acontecer, ENTÃO a pílula mostra "● App · gravando" (+N com mais apps) por cerca de 4 s e depois fica só um ponto vermelho na borda esquerda enquanto o uso durar; passar o ponteiro mostra a linha de novo e o cartão aberto ganha uma linha do microfone; sem uso, o ponto some. O nome vem da descrição do executável (ex.: "Google Chrome"); caminhos de executável nunca vão para o log.
- DADO "Mostrar avisos recentes na Ilha" ligado pelo usuário e o acesso às notificações ainda não permitido, QUANDO a opção for ligada, ENTÃO a WinMcDock pede o acesso ao Windows uma vez, sem esperar a resposta.
- Aviso de volume (RF-011) na Ilha: pendente.

### RF-036 — Teclado e leitor de tela na Dock

A Dock pode ser usada sem mouse e lida por leitores de tela. Pedido aprovado pelo mantenedor em 17/dez/2026 ("Teclado + acessível"). Decisão técnica: ADR-022.

Critérios de aceite:
- DADO o atalho configurado (padrão Win+Shift+D; Geral → "Atalho para focar a Dock": Desligado, Win+Shift+D, Ctrl+Alt+D ou Ctrl+F3), QUANDO pressionado, ENTÃO a Dock recebe o foco e o anel de foco aparece no app em primeiro plano, ou no primeiro item. Uma Dock oculta automaticamente aparece e fica à mostra enquanto o modo durar.
- DADO o modo de foco, QUANDO o usuário usar ←/→, Home/End, ENTÃO o anel anda entre os itens (divisórias puladas, sem dar a volta) e a dica do item aparece. Enter ou Espaço ativam o item como um clique, Shift+F10 ou a tecla Menu abrem o menu de contexto, e Esc sai e devolve o foco à janela anterior.
- DADO o modo de foco, QUANDO o usuário clicar na Dock, trocar de janela ou ficar 30 s sem tecla, ENTÃO o modo termina e as teclas voltam a ser dos outros apps.
- DADO o mouse, QUANDO o usuário só usar o ponteiro, ENTÃO o anel de foco nunca aparece.
- DADO um cliente UI Automation (Narrador, Inspect), QUANDO ler a Dock principal, ENTÃO encontra uma barra de ferramentas "WinMcDock" com um filho por item (divisórias fora), com nome (app, "Volume: 62%", "Relógio 10:31, …"), papel Botão (relógio: item de lista), estado em `ItemStatus` ("Aberto, fixado, em primeiro plano"), retângulo na tela e Invoke que ativa o item.
- DADO o alto contraste do Windows ligado, QUANDO a Dock for desenhada, ENTÃO usa as cores do sistema, opacas, inclusive no anel de foco.
- Fora desta versão: cópias da Dock nos outros monitores sem UI Automation.

### RF-037 — Temas da Dock

Galeria de temas próprios da Dock em Aparência, com prévia real e ajustes por cima. Pedido do mantenedor em 17/dez/2026. Spec: [`specs/temas-da-dock.md`](specs/temas-da-dock.md); tabela de temas em [`DESIGN.md`](DESIGN.md) §10.1.

Critérios de aceite:
- DADO a galeria, QUANDO o usuário escolher um cartão, ENTÃO a Dock e a prévia mudam na hora; "Padrão" mantém o material e o tema claro/escuro de antes.
- DADO qualquer tema e ajuste (destaque, fundo, opacidade, borda, brilho, cantos, indicador), QUANDO desenhado sobre qualquer papel de parede, ENTÃO o texto fica a ≥ 4,5:1 e glifos, pontos e destaque a ≥ 3:1.
- DADO ajustes feitos, QUANDO o usuário clicar em "Restaurar", ENTÃO os ajustes voltam ao padrão e o tema fica.
- DADO uma config de antes dos temas, QUANDO lida, ENTÃO abre no "Padrão" com o mesmo visual.

### RF-034 — Atualização pelo próprio app (iniciada pelo usuário)

Na cópia portátil, o usuário verifica se há versão nova no GitHub Releases e atualiza no próprio lugar com um clique, sem baixar o ZIP de novo. A verificação só acontece por pedido: botão "Verificar atualizações" em Control Center → Sobre, ou a opção "Verificar ao abrir", desligada por padrão. Nada é baixado nem instalado sem o clique em "Atualizar". Pedido do mantenedor (16/dez/2026). Decisão, contrato de assets e modelo de ameaças: ADR-019 (Proposta) e [SECURITY](../SECURITY.md).

Critérios de aceite:
- DADO o app instalado, QUANDO o usuário não pedir verificação e "Verificar ao abrir" estiver desligado, ENTÃO o app não faz nenhuma chamada de rede.
- DADO uma release publicada com versão maior, QUANDO o usuário clicar em "Verificar atualizações", ENTÃO vê a versão nova e o link "Ver novidades", e nada é baixado ainda.
- DADO a mesma versão, uma mais antiga, rascunho ou pré-release, QUANDO verificar, ENTÃO aparece "Você já tem a versão mais recente" e não há downgrade.
- DADO "Atualizar", QUANDO o download terminar, ENTÃO o tamanho e o SHA-256 conferem com o `SHA256SUMS` da mesma release. Se não conferirem, o arquivo é apagado e nada muda.
- DADO um download verificado, QUANDO a troca ocorrer, ENTÃO o `windock.exe` é substituído no mesmo lugar sem administrador, o app reabre na versão nova e o arquivo da versão anterior é apagado depois que a Dock aparece.
- DADO falha em qualquer passo (rede, verificação, rename, início do novo processo), QUANDO ela ocorrer, ENTÃO a versão anterior continua no lugar e o erro é mostrado.
- DADO uma pasta sem permissão de escrita (ex.: Program Files), QUANDO o usuário pedir para atualizar, ENTÃO o app oferece abrir a página da release para o download manual.
- DADO sem rede, limite de taxa do GitHub ou repositório sem release, QUANDO verificar, ENTÃO aparece uma mensagem clara e o resto do app segue igual (RNF-018).

## Requisitos não funcionais

Todos os valores são **metas preliminares, não resultados medidos**. Nenhum resultado de teste deve ser registrado sem medição efetiva. Metodologia (ferramentas, condições, relatório) em [QUALITY](QUALITY.md).

| ID | Categoria | Meta | Condição | Como se verifica |
|---|---|---|---|---|
| RNF-001 | Memória em repouso | 20 a 50 MB (preferencial) | Private Bytes e Working Set, Dock ociosa, release | Medição por ferramenta do sistema após aquecimento; relatório de benchmark |
| RNF-002 | CPU em repouso | Média abaixo de 0,5% de um núcleo | 10 min sem interação | Amostragem de CPU do processo |
| RNF-003 | Animação | 60 FPS ou mais; acompanhar 120/144 Hz quando viável; animação por tempo, não por frame | Magnificação e transições | Tempo de frame medido; teste em monitores de alta taxa |
| RNF-004 | GPU e renderização | Sem renderização contínua sem animação ativa; GPU próxima de 0% em repouso | Dock ociosa | Contagem de frames em repouso; contador de GPU do sistema |
| RNF-005 | Inicialização | Menos de 1 s do processo até a Dock visível | Cold start, build release | Medição de ponta a ponta, repetida |
| RNF-006 | Responsividade | Hover no próximo frame; clique até ação disparada abaixo de 100 ms; UI nunca bloqueia em chamada do sistema | Interação normal | Instrumentação de latência; revisão de que chamadas bloqueantes saem da thread de UI |
| RNF-007 | Estabilidade | 72 h contínuas sem falha e sem crescimento de memória, handles ou GDI acima de 10% após aquecimento | Uso com eventos de janela simulados | Teste de longa duração com amostragem periódica |
| RNF-008 | Segurança | Sem admin, sem injeção, sem alteração permanente do sistema | Todo o ciclo de uso | Revisão conforme [SECURITY](../SECURITY.md); auditoria de dependências |
| RNF-009 | Privacidade | Nenhum dado sai da máquina; logs sem dado pessoal desnecessário | Operação normal | Revisão de código e de logs; ausência de acesso à rede |
| RNF-010 | Compatibilidade | Windows 11 22H2 ou superior, x64; Explorer padrão; coexistência com a barra nativa | Alvo de validação | Matriz de testes manuais e automatizados |
| RNF-011 | Acessibilidade | Teclado, foco visível, contraste, escala de texto, alto contraste, redução de movimento e UI Automation (Control Center pelo AccessKit do Slint; Dock por provedor UIA próprio, ADR-022) | Todas as telas e a Dock | Checklist de acessibilidade; teste com leitor de tela |
| RNF-012 | Manutenibilidade | Módulos com fronteira clara; `unsafe` só em `platform/` (adapter Windows; adapter Linux a partir da Fase 7), conforme ADR-004; clippy sem warnings | Todo o código | Quality gates em [QUALITY](QUALITY.md); revisão |
| RNF-013 | Testabilidade | `core`, `config` e `animation` testáveis sem Windows real (sem FFI) | Testes unitários | Testes rodando sem dependência de plataforma |
| RNF-014 | Observabilidade | `tracing` estruturado, log local rotativo, nível configurável, sem envio remoto | Execução normal e falhas | Inspeção do log; teste de rotação |
| RNF-015 | Portabilidade entre configurações | DPI de 100 a 300%, escalas mistas, coordenadas negativas, temas claro/escuro, alto contraste, idiomas, 60 a 144 Hz | Configurações de teste | Matriz de configurações; testes manuais |
| RNF-016 | Recuperação após falhas | Config corrompida vai a backup ou padrão; falha não deixa a barra nativa oculta; reinício do Explorer (`TaskbarCreated`) tratado | Injeção de falhas | Testes de recuperação |
| RNF-017 | Eficiência energética | Zero timers de alta frequência; sem despertares em repouso; respeitar economia de energia | Dock ociosa, notebook na bateria | Medição de despertares; revisão de timers |
| RNF-018 | Operação offline | 100% das funções sem internet | Sem rede | Execução com a rede desligada |
| RNF-019 | Portabilidade de código | `core`, `presentation`, `animation`, `config`, `icons` (normalização) e o design system compilam e testam em Windows e Linux; `cfg(target_os)` só em `platform/` e na composição em `application/` | Desde a Fase 1 na CI | Matriz de CI Windows + Linux; verificação de `cfg` |
| RNF-020 | Distribuição confiável | Build a partir de tag, `Cargo.lock` e toolchain fixados, `--locked`, SHA-256 por artefato; reprodutível quando viável | Release | Pipeline de release; verificação de checksum |

## Roadmap

Toda fase começa **somente com autorização explícita do mantenedor**. Hoje só a Fase 0 está autorizada.

| Fase | Nome | Entregáveis | Critério de saída | Status |
|---|---|---|---|---|
| 0 | Product Foundation | Briefing, PRD, arquitetura, stack, design system, segurança, convenções, riscos, ADRs, templates | Documentação coerente e revisada pelo mantenedor; marcadores `[PRECISA ESCLARECER]` triados | Em andamento (única autorizada) |
| 1 | Desktop Foundation | `desktop/`, ambiente Rust, bootstrap, janela nativa sem borda, integração básica com Windows, posicionamento automático, ciclo de vida, estrutura modular, PoCs bloqueantes (01 a 03), schema e loader de config, CI de fmt/clippy/test | Dock vazia aparece posicionada e fecha limpa; RF-022 (Windows) e RF-012 (monitor principal + DPI) atendidos; PoC-01 a 03 decididas em ADR; quality gates verdes | Não autorizada |
| 2 | Visual Foundation | Container unificado, tokens, vidro, ícones reais, layout dinâmico, tooltips, indicadores visuais, animações, Dynamic Magnification | Visual aprovado pelo mantenedor contra a referência; RF-001, RF-002, RF-006, RF-021 atendidos; PoC-04 e PoC-05 decididas | Não autorizada |
| 3 | Application Integration | Descoberta de apps, abertura, fixados, janelas, alternância, indicadores reais, cache de ícones, menu de contexto | RF-003 a RF-005, RF-007, RF-008, RF-017, RF-021 atendidos; PoC-06 e PoC-07 decididas | Não autorizada |
| 4 | System Integration | Relógio, calendário, volume, rede, idioma, bateria e demais integrações viáveis | RF-010 e RF-011 atendidos no que for viável; PoC-09, 10 e 14 decididas | Não autorizada |
| 5 | Desktop Experience | Múltiplos monitores, auto-hide, tela cheia, painel de configurações, drag and drop, inicialização automática, ocultação reversível da barra nativa | RF-009, RF-012 a RF-016 atendidos; PoC-12 e PoC-13 decididas | Não autorizada |
| 6 | Quality and Distribution | Testes automatizados e de integração, benchmarks, memória, DPI, estabilidade prolongada, CI/CD, instalador EXE e ZIP portátil (Windows x64), checksums, docs de distribuição, preparação de release | RNF medidos e relatados; artefatos com SHA-256; release em rascunho | Não autorizada |
| 7 | Linux Integration | Adapter Linux (X11 e Wayland), capacidades e fallbacks por ambiente (KDE Plasma, GNOME), AppImage, DEB e RPM x64 | RF-022 e RF-023 atendidos conforme a matriz; PoC-15 a 18 decididas | Não autorizada |

### Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026)

**Só Windows x64.** Escopo mínimo: Dock nativa e unificada, itens do sistema Iniciar, Pesquisa, **Visão de Tarefas** e **Lixeira** (esta no fim da área de apps, antes do divisor), material refinado, ícones reais e normalizados, abertura de aplicativos, indicadores reais de execução, gerenciamento básico de janelas, Dynamic Magnification, relógio e data (RF-010), controle de volume (RF-011), **Mostrar área de trabalho (RF-025)**, Control Center básico, ícone na bandeja do sistema, inicialização com o Windows opcional (RF-014), persistência local e build x64 com ZIP portátil e SHA-256. Antes de qualquer GitHub Release, o mantenedor testa o build localmente.

> Este escopo substitui a proposta anterior, que deixava painel de configurações e controles do sistema fora da 0.1.0. As notas abaixo que dizem o contrário ficam superadas por ele.

- RF-016 (modo "barra principal", pedido do mantenedor em 16/dez/2026): entra no 0.1.0 **condicionado à PoC-12** (executada em 16/dez/2026; hover, tecla Win e reinício do Explorer ainda NÃO PROVADOS) e à aprovação do ADR-020.
- `[PRECISA ESCLARECER: instalador EXE entra no 0.1.0 ou no 0.2?]`
- No marco 0.1.0 não há painel de configurações (RF-015 é Fase 5); a atribuição proposta do Slint é o selo no README e na página da release — decisão dentro de [PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição].
- Atualização pelo próprio app (RF-034): **condicionado ao ADR-019**, que está em Proposta.
- Ficam para versões seguintes: calendário, controles do sistema, Fase 5 e Linux.
- Desde a Fase 1 a CI, quando existir, compila e testa as camadas compartilhadas também em Linux, para impedir vazamento de dependência do Windows.

## Backlog priorizado para a primeira implementação desktop (Fase 1)

Itens em ordem de execução. Papel sugerido: **Opus** especifica, decide e revisa; **Sonnet** implementa. Qualquer item em `platform::windows`, com `unsafe`, threads ou persistência tem revisão crítica do Opus. Nada daqui começa sem autorização da Fase 1.

| # | Item | Fecha (RF, PoC, ADR) | Agente |
|---|---|---|---|
| 1 | Triar os `[PRECISA ESCLARECER]` da Fase 0 (Windows 10, licença do Slint, instalador, marca, assinatura) com o mantenedor | ADR-003 (licença), ADR-011 | Opus |
| 2 | Fixar toolchain e MSRV; criar `desktop/` (pacote `winmcdock`, bin `windock`, lib) com módulos vazios conforme a arquitetura | ADR-002 | Sonnet (Opus revisa a estrutura) |
| 3 | `diagnostics`: `tracing`, log local rotativo, panic hook | ADR-006, RNF-014 | Sonnet |
| 4 | `core`: estado da Dock, comandos e eventos puros, com testes unitários | RNF-013 | Opus especifica, Sonnet implementa |
| 5 | `config`: schema versionado, validação, gravação atômica com backup, loader | RF-017 (parte), ADR-005, RNF-016 | Opus especifica, Sonnet implementa |
| 6 | PAL: traits por área e `Capabilities`; adapter Windows mínimo | RF-022, ADR-004 | Opus especifica, Sonnet implementa, Opus revisa |
| 7 | PoC-01: janela Slint/winit sem borda, transparente, topmost, fora da Alt+Tab, sem roubar foco, com acesso ao HWND | PoC-01, ADR-003, ADR-012 | Opus decide, Sonnet implementa a PoC |
| 8 | PoC-03: click-through da área transparente acima da Dock | PoC-03, RF-001 | Sonnet (Opus revisa) |
| 9 | PoC-02: custo de memória, CPU e GPU por renderizador, em repouso e animando a 60/120/144 Hz | PoC-02, ADR-010, RNF-001..004 | Sonnet mede; Opus decide |
| 10 | Posicionamento automático e DPI do monitor principal; single instance | RF-001 (parte), RF-012 (parte) | Sonnet |
| 11 | Ciclo de vida: inicialização, encerramento limpo, tratamento de `TaskbarCreated` | RNF-016 | Sonnet (Opus revisa) |
| 12 | CI de fmt, clippy e testes em Windows e Linux para as camadas compartilhadas | ADR-014, RNF-019 | Sonnet |
| 13 | Revisão final da fase e registro das decisões dos PoCs em ADR | ADR-003, ADR-010, ADR-012 | Opus |
| 14 | Mostrar área de trabalho: `DesktopToggle` no adapter Windows (`ToggleDesktop`), item `ShowDesktop` com divisor depois do relógio, tooltip, hover, teclado, opção em Sistema no Control Center, preferência persistida; validar com a PoC-19 | RF-025, PoC-19 | Opus (adapter), Sonnet (UI e Control Center) |

## Fluxos principais

**Abrir aplicativo.** O usuário clica em um item fixado. A UI emite um comando; o `core` valida; a plataforma inicia o aplicativo em worker (sem bloquear a UI); o item entra no estado Launching; o evento de janela criada devolve o estado Running. Falha vira estado Attention e entrada de log.

**Focar janela.** O usuário clica em um aplicativo em execução. O `core` escolhe a janela alvo; a plataforma restaura (se minimizada) e tenta focar, respeitando as regras de foreground. Se o sistema recusar o foco, o item sinaliza atenção em vez de falhar em silêncio.

**Fixar e desafixar.** Pelo menu de contexto, o `core` altera a lista de fixados; a configuração é gravada de forma atômica; a Dock reflete a mudança com animação.

**Magnificação.** O movimento do cursor sobre a Dock gera um evento; o motor de animação calcula a escala por distância horizontal e interpola por tempo; a UI redesenha só enquanto há animação; ao sair, a escala retorna e a renderização para.

## Fora de escopo e backlog

Fora de escopo por decisão (não implementar sem aval e ADR):

- Uso de runtimes web embarcados, backend HTTP local, banco relacional, nuvem obrigatória, conta, login e telemetria por padrão.
- Ativos, ícones, marcas ou fontes proprietárias da Apple.
- Injeção de código em processos de terceiros; encerrar o Explorer; alterar permanentemente o sistema.
- Barra separada para a bandeja do sistema.

Tecnicamente inviável ou incerto por falta de API pública (registrado como limite, não promessa):

- Enumerar ou replicar os ícones da bandeja de terceiros (PoC-14).
- Ler badges, overlays ou notificações de outros aplicativos (PoC-11; RF-018 permanece em Pesquisa).
- Trocar o dispositivo de áudio padrão por API documentada (PoC-09); usar o painel de som do sistema como alternativa.
- Garantia de foco em qualquer cenário, dadas as regras de foreground (PoC-07).
- Painéis do KDE e do GNOME (RF-016 é só Windows).

Backlog sem data (depende de aprovação): RF-018, RF-019, RF-020, ARM64, suporte a Windows 10.

Idioma da interface: `[PRECISA ESCLARECER: idiomas da interface do WinMcDock (pt-BR, en, ambos)?]`

Pastas futuras citadas sem link: `desktop/`, `doc/specs/` (specs de feature), `doc/milestones/` (docs de fase), `doc/benchmarks/` (relatórios de benchmark). O processo de feature e as Definitions of Ready e Done ficam em [feature/README](templates/feature/README.md).
