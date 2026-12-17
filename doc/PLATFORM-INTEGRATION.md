# Integração com a Plataforma — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Esta é a **casa** das APIs de sistema (Windows e Linux), da matriz de compatibilidade, dos fallbacks e das provas de conceito (PoC-01..19). Nada aqui está implementado ou testado: são APIs **candidatas**. Só afirmamos o que consta na documentação oficial; o resto é "a validar na PoC-NN". Contexto de camadas em [`ARCHITECTURE.md`](ARCHITECTURE.md); decisões em [`DECISIONS.md`](DECISIONS.md); stack em [`STACK.md`](STACK.md).

> Aviso: WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

Regra de ouro: **não presumir equivalência** entre Windows, X11 e Wayland. API não documentada não é caminho principal (seção 5). Invenção de API é proibida: se não foi validada, vira PoC.

## 1. Matriz de compatibilidade

Valores: **Suportado** (documentado e coberto por PoC concluída — nenhum ainda, pois nenhuma PoC foi executada) · **Degradado** (funciona com limite conhecido) · **Indisponível** (sem caminho documentado) · **A validar (PoC-NN)**. Na Fase 0 nenhuma célula é "Suportado" por prova; a coluna Windows indica o caminho documentado a validar.

| Funcionalidade | Windows 11 | Linux X11 | Linux Wayland KDE Plasma | Linux Wayland GNOME |
|---|---|---|---|---|
| Posicionar e reservar área (Dock não cobre janelas maximizadas) | Suportado: AppBar na borda inferior do monitor principal (`ABM_NEW`/`ABM_SETPOS`; PoC-12, 16/dez/2026); ligado só no modo barra principal (ADR-020, Proposta) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Transparência da janela | A validar (PoC-01, PoC-04) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Blur atrás da janela | A validar (PoC-04; build 22621+) | A validar (PoC-15) | A validar (PoC-16; `org_kde_kwin_blur`) | A validar (PoC-17) |
| Ícones reais dos apps | A validar (PoC-05) | A validar (PoC-18) | A validar (PoC-18) | A validar (PoC-18) |
| Mostrar área de trabalho (RF-025) | A validar (PoC-19; `IShellDispatch4::ToggleDesktop`) | A validar (`_NET_SHOWING_DESKTOP`, EWMH) | A validar (`_NET_SHOWING_DESKTOP` via KWin) | A validar; provável Indisponível |
| Enumerar janelas de terceiros | A validar (PoC-06) | A validar (PoC-15; `_NET_CLIENT_LIST`) | A validar (PoC-16) | A validar (PoC-17) |
| Ativar e focar janela | A validar (PoC-07) | A validar (PoC-15; `_NET_ACTIVE_WINDOW`) | A validar (PoC-16) | A validar (PoC-17) |
| Minimizar e restaurar | A validar (PoC-07) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Agrupar janelas por app | A validar (PoC-06) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Miniaturas de janelas | Suportado (PoC-13: popup layered próprio) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Badges e notificações de apps | A validar (PoC-11); sem API pública para ler badge de outros apps | A validar (PoC-18; `com.canonical.Unity.LauncherEntry`) | A validar (PoC-18) | A validar (PoC-18) |
| Bandeja de terceiros | Indisponível (PoC-14: sem API pública para enumerar) | A validar (PoC-18; StatusNotifierItem) | A validar (PoC-18) | A validar (PoC-18) |
| Volume e mudo | A validar (PoC-09) | A validar (PoC-18) | A validar (PoC-18) | A validar (PoC-18) |
| Trocar saída de áudio | Degradado: `IPolicyConfig` não documentado, exceção do ADR-021, com recuo para `ms-settings:sound`; troca real não provada | A validar (PoC-18) | A validar (PoC-18) | A validar (PoC-18) |
| Rede | A validar (PoC-10) | A validar (PoC-18; NetworkManager) | A validar (PoC-18) | A validar (PoC-18) |
| Bateria | A validar (`GetSystemPowerStatus`; PoC-09/10 cobrem Fase 4) | A validar (PoC-18; UPower) | A validar (PoC-18) | A validar (PoC-18) |
| Idioma do teclado | A validar (`GetKeyboardLayout`; Fase 4) | A validar (PoC-18) | A validar (PoC-18) | A validar (PoC-18) |
| Menu Iniciar e Pesquisa | A validar (PoC-08; não é contrato da Microsoft) | Indisponível como conceito; lançador do ambiente a validar (PoC-18) | A validar (PoC-18) | A validar (PoC-18) |
| Inicialização automática | A validar (chave Run do HKCU, documentada; Fase 5) | A validar (PoC-18; XDG Autostart) | A validar (PoC-18) | A validar (PoC-18) |
| Multi-monitor e DPI | A validar (Fase 1 para principal + DPI; Fase 5 para os demais) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Auto-hide | A validar (Fase 5; depende de PoC-01, PoC-03) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Tela cheia (a Dock se esconde) | A validar (`SHQueryUserNotificationState`; Fase 5) | A validar (PoC-15) | A validar (PoC-16) | A validar (PoC-17) |
| Ocultar a barra nativa | Suportado com ressalvas (PoC-12, 16/dez/2026): auto-hide documentado + ocultar as janelas da barra (classes internas, ADR-020 Proposta); após encerramento forçado a barra fica oculta até o próximo início ou `--restore-taskbar` | Indisponível (painéis KDE/GNOME fora de escopo; RF-016 é só Windows) | Indisponível (idem) | Indisponível (idem) |

## 2. Capabilities e fallbacks

`Capabilities` (ADR-004) é preenchida pelo adapter na inicialização. A UI e o `core` consultam; nunca assumem. Cada recurso vale **Suportado**, **Degradado** ou **Indisponível** (RF-022).

| Ausência | Degradação da UI |
|---|---|
| Blur indisponível (build do Windows sem backdrop, compositor sem protocolo) | Fundo translúcido sem blur, mantendo borda, sombra e contraste; sem erro (ADR-008) |
| Transparência indisponível | Fundo sólido do tema com mesmas formas |
| Miniaturas indisponíveis | Só tooltip com título da janela |
| Badges indisponíveis | Nenhum badge; indicadores de execução seguem |
| Bandeja de terceiros indisponível | Sem ícones de bandeja; atalho para a bandeja/overflow nativo só se houver caminho documentado |
| Trocar saída de áudio indisponível (`output_device_switch`) | O painel de volume lista as saídas; o clique abre `ms-settings:sound` (ADR-021) |
| Sem adaptador Wi-Fi (`wifi`) | Painel de rede sem interruptor nem lista de Wi-Fi; mostra "Conectado por cabo" quando há conexão |
| Sem rádio Bluetooth (`bluetooth`) | Painel de rede sem interruptor nem link de Bluetooth |
| Lista de Wi-Fi negada (acesso à localização) | Linha "Redes não listadas" que abre `ms-settings:privacy-location` |
| Foco não confiável (regras de foreground) | Alternar via abertura/restauração com limite conhecido; sinalizar estado "Attention" em vez de roubar foco |
| Reserva de área indisponível | Dock sobrepõe janelas; opção de auto-hide como alternativa |
| Menu Iniciar/Pesquisa sem caminho confiável | Item oculto ou desabilitado |
| Multi-monitor parcial | Dock só no monitor principal; opções de monitor desabilitadas |
| Ocultar barra nativa indisponível | Opção ausente; barra nativa preservada (ADR-009) |
| Linux: sem lista de janelas de terceiros (cenário possível no GNOME, PoC-17) | Dock apenas como lançador de apps fixados, sem indicadores de execução |

Regra: configuração salva com recurso indisponível na plataforma atual é preservada, mas ignorada e exibida como desabilitada, sem apagar o valor.

## 3. APIs Windows candidatas

Todas **candidatas**. Coluna "Status": *documentada* = existe na documentação oficial da Microsoft (assinatura e requisitos ainda a conferir na versão fixada do `windows-rs`); *a validar* = comportamento depende de PoC. Nenhuma foi exercitada neste repositório.

**Conferido em fonte nesta etapa (16/dez/2026):** só o mínimo de Windows 11 build 22621 de
`DWMWA_SYSTEMBACKDROP_TYPE`, o comportamento de `SHQueryUserNotificationState` com otimizações de tela cheia
(Microsoft Learn, seção Fontes) e os fatos de licença e renderizadores do Slint (ver [STACK](STACK.md)).
As demais linhas "documentada" vêm de conhecimento prévio da documentação oficial: assinatura, versão mínima e
requisitos de thread/COM são conferidos na Fase 1, contra a Microsoft Learn e a versão fixada do `windows-rs`.

| API | Uso no WinMcDock | Requisito de versão / thread / COM | Limitação e risco | Status |
|---|---|---|---|---|
| `EnumWindows` | Listar janelas de nível superior | Qualquer thread | Instantâneo; filtrar janelas invisíveis, ferramenta e "cloaked" (`DwmGetWindowAttribute` com `DWMWA_CLOAKED`) | Documentada; filtro a validar (PoC-06) |
| `SetWinEventHook` | Eventos de janela (criação, destruição, foco, mínimo) sem polling | Callback fora de contexto (`WINEVENT_OUTOFCONTEXT`) exige loop de mensagens na thread que instala | Volume de eventos; hook na thread de plataforma (ADR-012) | Documentada; a validar (PoC-06) |
| `RegisterShellHookWindow` | Notificações de shell (janela criada/ativada) | Janela própria com loop de mensagens | Comportamento além do documentado pode variar entre versões | Documentada; a validar (PoC-06) |
| `IShellDispatch4::ToggleDesktop` (objeto `Shell.Application`, `CLSID_Shell`) | Botão Mostrar área de trabalho (RF-025): mesmo efeito do botão nativo; o segundo chamado restaura as janelas | COM em STA; chamar na thread de plataforma; shell32 do Windows | Depende do Explorer em execução (falha com `ExplorerRestarted` deve ser tratada); efeito sobre a própria janela topmost/toolwindow da Dock a validar | Documentada ([referência](https://learn.microsoft.com/en-us/windows/win32/shell/ishelldispatch4-toggledesktop), informada pelo mantenedor); a validar (PoC-19) |
| `SHGetPropertyStoreForWindow` + `PKEY_AppUserModel_ID` (AppUserModelID) | Identidade do app e agrupamento | COM; chamada fora da thread de UI | Nem toda janela expõe AppUserModelID; apps empacotados via `ApplicationFrameHost.exe` | Documentada; a validar (PoC-06) |
| `ShellExecuteExW` | Abrir app, arquivo, URI (`ms-settings:`) | COM inicializado na thread (STA) recomendado; worker | Pode bloquear; erro e elevação (UAC) a tratar | Documentada |
| `SetForegroundWindow` | Trazer janela de terceiros ao primeiro plano | Sujeita às regras de foreground | **Restrição:** só funciona se o processo chamador atende às condições documentadas (ex.: ser o processo em primeiro plano, ter recebido o último input, ou outras listadas). Chamada sem direito pode apenas piscar o botão da barra. **Tensão com `WS_EX_NOACTIVATE`:** a Dock não se ativa para não roubar foco, logo normalmente não é o processo em primeiro plano nem recebe "o último input" no sentido da regra; o direito de chamar deve ser conferido na PoC-07 | Documentada; a validar (PoC-07) |
| `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, `WS_EX_TOPMOST` (estilos) | Dock sem foco, fora da Alt+Tab, sempre acima | Aplicados ao HWND (obtido via `raw-window-handle` no Slint/winit) | Interação com o toolkit pode redefinir estilos; clique sem ativar exige tratamento de mensagens | Documentada; a validar (PoC-01) |
| `ShowWindow` | Minimizar/restaurar janela de terceiros | Qualquer thread | Janela de processo elevado pode ignorar (UIPI); restauração de janela minimizada tem nuances de foreground | Documentada; a validar (PoC-07) |
| `SetWindowPos` | Posicionar a Dock | Thread dona da janela | Coordenadas virtuais negativas em multi-monitor; DPI | Documentada; a validar (PoC-01) |
| `SHAppBarMessage` (`ABM_NEW`, `ABM_SETPOS`, `ABM_QUERYPOS`, `ABM_SETSTATE`) | Reservar área de trabalho; estado da barra nativa (auto-hide) | Janela própria para callback | Reservar área coexiste com a barra nativa e outras appbars; ocultar barra via `ABS_AUTOHIDE` altera preferência do usuário e **precisa ser restaurada** | Documentada; a validar (PoC-01, PoC-12) |
| `EnumDisplayMonitors`, `GetMonitorInfoW` | Monitores, área de trabalho, monitor principal | Qualquer thread | Reconfiguração dinâmica (`WM_DISPLAYCHANGE`) | Documentada |
| `SetProcessDpiAwarenessContext` (Per-Monitor v2), `GetDpiForMonitor`/`GetDpiForWindow`, `WM_DPICHANGED` | DPI correto por monitor; tokens em DIP | Per-Monitor v2 documentado a partir do Windows 10 1703; ideal declarar no manifesto | O toolkit (Slint/winit) pode já definir a consciência de DPI: **conflito de dupla definição** a validar; escalas mistas | Documentada; a validar (PoC-01) |
| `SHGetFileInfoW` | Ícone e nome de arquivo/app | COM/thread de worker | Resolução limitada; usar como fallback | Documentada; a validar (PoC-05) |
| `IShellItemImageFactory::GetImage` | Ícone em alta resolução | COM (STA em worker) | Apps empacotados e transparência alfa a validar | Documentada; a validar (PoC-05) |
| `SHGetImageList` com `SHIL_JUMBO` | Ícone jumbo (lista de imagens do sistema) | COM | Tamanho máximo fixo; qualidade varia por app | Documentada; a validar (PoC-05) |
| `DwmSetWindowAttribute` com `DWMWA_SYSTEMBACKDROP_TYPE` | Backdrop do sistema (Mica, Acrylic, "tabbed") atrás da janela | **Windows 11 build 22621 mínimo** (Microsoft Learn, enum `DWM_SYSTEMBACKDROP_TYPE` e `DWMWINDOWATTRIBUTE`). A página do atributo também menciona suporte adicional "em atualização futura" para a build 26100: conferir o texto vigente | Combinação com janela transparente do Slint não garantida; é material do sistema, não "blur com raio configurável" | Documentada; a validar (PoC-04) |
| `DwmExtendFrameIntoClientArea` | Estender moldura para a área cliente (necessário em alguns fluxos de backdrop) | Windows 11 para backdrop | Interação com transparência do toolkit | Documentada; a validar (PoC-04) |
| `DwmRegisterThumbnail` | Miniaturas ao vivo de janelas | Janela top-level própria como destino | Convívio com a janela do Slint; custo | Documentada; validada na PoC-13 (popup layered) |
| DirectComposition / Direct2D | Composição e desenho (backdrop; plano B de UI) | Windows 8+ (a conferir) | Segundo motor gráfico só com ADR | Documentada; a validar (PoC-04) |
| `IAudioEndpointVolume` (Core Audio) | Volume e mudo do dispositivo padrão | COM; thread com COM inicializado | Dispositivo padrão muda: observar | Documentada; a validar (PoC-09) |
| `IAudioSessionManager2` + `IAudioSessionControl2` (Core Audio, captura) | Quais apps usam o microfone agora (Island, RF-033): sessões `AudioSessionStateActive` em todo endpoint de captura ativo; eventos `IAudioSessionNotification`, `IAudioSessionEvents` e `IMMNotificationClient`, sem polling (`platform/windows/mic.rs`) | Thread MTA própria | Só identidade do app (nome, exe), nunca áudio; sessão multiprocesso ou processo protegido sai com nome genérico | Documentada; implementada, a ligar na Island |
| `IMMNotificationClient` | Eventos de dispositivo de áudio e padrão alterado | COM; callback em thread do sistema | Reentrância; encaminhar por canal | Documentada; a validar (PoC-09) |
| `INetworkListManager` (COM) ou WinRT `NetworkInformation` | Estado de conectividade | COM | Granularidade (Wi-Fi/cabo) limitada | Documentada; a validar (PoC-10) |
| `GetSystemPowerStatus` | Bateria e energia | Qualquer thread | Polling baixo ou `WM_POWERBROADCAST` | Documentada |
| `GetKeyboardLayout` | Idioma de entrada | Por thread: obter o layout da thread da janela em primeiro plano | Retorna layout da thread informada; mudar de janela muda o resultado | Documentada; a validar |
| `SHQueryUserNotificationState` | Detectar tela cheia, apresentação e modo de não perturbe | Qualquer thread | Valores como `QUNS_RUNNING_D3D_FULL_SCREEN`, `QUNS_BUSY`; relatos de que jogos em tela cheia podem retornar `QUNS_BUSY`; não cobre toda janela em tela cheia | Documentada; a validar (Fase 5) |
| `RegisterWindowMessage("TaskbarCreated")` | Reagir à reinicialização do Explorer | Janela própria recebe a mensagem | Necessário para restaurar estado (RNF-016) | Documentada |
| Chave `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Inicialização automática sem admin | Escrita em HKCU | Opt-in e removível; antivírus pode alertar | Documentada |
| `SendInput` | Acionar Menu Iniciar/Pesquisa (ex.: tecla Windows) | Qualquer thread | Efeito não é contrato; sujeito a UIPI; injeção de entrada pode parecer suspeita para antivírus | Documentada (API); comportamento a validar (PoC-08) |
| `ITaskbarList3` (overlay/progresso) | Referência: apps definem o próprio overlay | — | Escrita pelo próprio app; **não** serve para ler badge alheio | Documentada; leitura inviável (PoC-11) |
| `UserNotificationListener` (WinRT) | Notificações de terceiros | Consentimento do usuário (opção global de privacidade "acesso às notificações") | Leu avisos num `.exe` sem pacote com o consentimento já `Allow`; estado negado ou não definido não testado | Documentada; parcialmente provada (PoC-11, §6.1) |
| `GlobalSystemMediaTransportControlsSessionManager` (WinRT, GSMTC) | Mídia em reprodução e comandos (RF proposto em [`COMPETITIVE-ANALYSIS.md`](COMPETITIVE-ANALYSIS.md), §10.5) | Provado em MTA (STA não provado); eventos por sessão, reassinar a cada `CurrentSessionChanged` | Posição chega por evento do app (~2,3–4,5 s no app observado); extrapolar com o relógio | Documentada; viável sem pacote (PoC-20, §6.1) |
| URI `ms-settings:sound` | Abrir configuração de som | Via `ShellExecuteExW` | URI de configurações pode mudar | Documentada |
| `IMMDeviceEnumerator::EnumAudioEndpoints` + `PKEY_Device_FriendlyName` | Lista de saídas do painel de volume (ADR-021, `platform/windows/audio_devices.rs`) | COM; worker; observador `IMMNotificationClient` em thread MTA própria, só com o painel aberto | Ids e nomes nunca vão ao log | Documentada; lida nesta máquina (17/dez/2026) |
| `IPolicyConfig::SetDefaultEndpoint` | Trocar a saída padrão (console, multimídia, comunicações) | COM; worker | **Não documentada** (exceção do ADR-021): slot fixado por teste, recuo para `ms-settings:sound` | Objeto criado nesta máquina; troca NÃO PROVADA |
| Native Wifi (`WlanOpenHandle`, `WlanEnumInterfaces`, `WlanGetAvailableNetworkList`, `WlanScan`, `WlanConnect`, `WlanRegisterNotification`) | Redes do painel de rede, conexão por perfil salvo, avisos de varredura e conexão (`platform/windows/wifi.rs`) | Worker; callback em thread do serviço WLAN | Builds recentes negam a lista sem acesso à localização (`ERROR_ACCESS_DENIED`); SSIDs nunca vão ao log | Documentada; sem adaptador nesta máquina, NÃO PROVADA com Wi-Fi |
| `Windows.Devices.Radios` (`Radio.GetRadiosAsync`, `SetStateAsync`) | Ligar e desligar Wi-Fi e Bluetooth (`platform/windows/bluetooth.rs`) | WinRT; worker | Política do sistema ou modo avião podem recusar | Documentada; leitura provada (12 ms), troca NÃO PROVADA |
| `GetKeyboardLayoutList`, `GetKeyboardLayoutNameW`, `PostMessage(WM_INPUTLANGCHANGEREQUEST)` | Idiomas instalados, nome do layout e troca na janela em primeiro plano (`platform/windows/input_lang.rs`) | Lista em worker (ativa cada layout só na thread do worker para ler o nome) | Apps podem ignorar o pedido | Documentada; lista provada nesta máquina |

## 4. Tecnologias Linux candidatas

Nada aprovado; todas dependem de PoC da Fase 7 (ADR-013).

| Tecnologia | Uso candidato | Observação | PoC |
|---|---|---|---|
| EWMH/ICCCM (X11) | Janela dock (`_NET_WM_WINDOW_TYPE_DOCK`), reserva (`_NET_WM_STRUT_PARTIAL`), lista (`_NET_CLIENT_LIST`), ativação (`_NET_ACTIVE_WINDOW`) | Crate candidata `x11rb` | PoC-15 |
| `wlr-layer-shell` (Wayland) | Posição e camada da Dock | Suporte varia por compositor | PoC-16 |
| `ext-foreign-toplevel-list`, protocolo de gerenciamento de janelas do Plasma | Lista e ativação de janelas | Cobertura varia por compositor | PoC-16, PoC-17 |
| `xdg-activation` | Ativar janela com token | Regras do compositor | PoC-16 |
| `org_kde_kwin_blur` | Blur no KDE Plasma | Específico do KWin | PoC-16 |
| Mutter (GNOME) | Sem `wlr-layer-shell` nem lista de janelas de terceiros para clientes comuns (a confirmar); XWayland; possível extensão do GNOME Shell | Pode resultar em suporte degradado | PoC-17 |
| D-Bus (`zbus` candidata) | NetworkManager (rede), UPower (bateria), StatusNotifierItem (bandeja) | — | PoC-18 |
| Freedesktop: Desktop Entry, Icon Theme, XDG Base Directory, XDG Autostart | Apps, ícones, caminhos, autostart | Caminhos em [`ARCHITECTURE.md`](ARCHITECTURE.md) | PoC-18 |
| PipeWire / PulseAudio | Volume e saída de áudio | — | PoC-18 |
| `com.canonical.Unity.LauncherEntry` | Badges de apps | Adoção por apps a validar | PoC-18 |

## 5. Não usar como caminho principal

Proibido como caminho principal; só com ADR próprio, e nunca como única forma de uma função essencial.

| Item | Motivo |
|---|---|
| `SetWindowCompositionAttribute` (blur não documentado) | API não documentada; pode mudar entre builds (ADR-008) |
| `IPolicyConfig` (trocar dispositivo de áudio padrão) | Interface não documentada; usada só pela exceção do ADR-021, atrás de capacidade e com recuo para `ms-settings:sound` |
| Ler a toolbar da bandeja do Explorer | Estrutura interna do Explorer; não é contrato |
| Injeção de DLL ou hooks in-process em processos de terceiros | Risco de segurança e antivírus; contraria RNF-008 |
| Classes internas do Explorer (ex.: `Shell_TrayWnd`) como contrato | Não documentadas como interface; podem mudar com atualizações |
| Substituir o shell | Contraria ADR-009 |

## 6. Provas de conceito (PoC-01..PoC-20)

Critérios são **metas de aceitação**, não resultados. Cada PoC gera relatório em `doc/benchmarks/` (pasta futura) quando medir desempenho, e decide ADR/RF indicados. Nenhuma foi executada.

| PoC | Pergunta | Critério de sucesso mensurável | Fase | Destrava |
|---|---|---|---|---|
| PoC-01 | Janela Slint/winit sem borda, transparente, topmost, fora da Alt+Tab e da barra (`WS_EX_TOOLWINDOW`), sem roubar foco (`WS_EX_NOACTIVATE`), com acesso ao HWND? | Clique na Dock não altera a janela em primeiro plano (verificado por `GetForegroundWindow`); janela ausente da Alt+Tab e da barra; HWND obtido; zero bordas; DPI 100% e 200% corretos | 1 | ADR-003, ADR-012; RF-001, RF-022 |
| PoC-02 | Custo de memória/CPU/GPU dos renderizadores (FemtoVG, Skia, software) em repouso e animando a 60/120/144 Hz? | Medição por renderizador: Working Set e Private Bytes em repouso, CPU média em repouso por 10 min, GPU em repouso, FPS e percentis de tempo de quadro; comparar com RNF-001..004; relatório com metodologia | 1 | ADR-010; RF-006; RNF-001..004 |
| PoC-03 | Hit-testing e click-through da área transparente acima da Dock sem bloquear cliques nas janelas de trás? | Clique na área transparente chega à janela de baixo em 100% das tentativas de um roteiro fixo; clique na Dock é recebido; sem regressão com magnificação | 1 | RF-001, RF-006; ADR-003 |
| PoC-04 | Blur real atrás da janela (`DWMWA_SYSTEMBACKDROP_TYPE`, `DwmExtendFrameIntoClientArea`, DirectComposition) combinado com janela transparente do Slint; fallback? | Backdrop visível atrás da janela no Windows 11 22H2+ sem artefatos; fallback sem blur ativado automaticamente em build sem suporte; sem aumento de CPU/GPU em repouso acima de limite fixado no relatório | 2 | ADR-008; RF-002 |
| PoC-05 | Ícones em alta resolução (`IShellItemImageFactory::GetImage`, `SHGetImageList` + `SHIL_JUMBO`, `SHGetFileInfoW`), incluindo apps empacotados e DPI? | Para um conjunto fixo de apps (clássico, MSIX/UWP, atalho), ícone com ao menos o tamanho físico exigido em 100–200% de DPI, sem fundo preto, em tempo de extração medido e registrado | 2 | ADR-015; RF-003, RF-021 |
| PoC-06 | Identidade de app e agrupamento (AppUserModelID via `SHGetPropertyStoreForWindow`, caminho do processo, apps empacotados via `ApplicationFrameHost.exe`)? | Janelas de um conjunto fixo de apps agrupadas corretamente; casos sem AppUserModelID tratados por regra documentada; eventos sem polling | 3 | ADR-012; RF-004, RF-005 |
| PoC-07 | Foco e restauração respeitando as regras de foreground quando a Dock não se ativa? | Alternância bem-sucedida em taxa registrada num roteiro (janela normal, minimizada, em outro monitor, elevada); casos de falha catalogados com fallback | 3 | RF-005 |
| PoC-08 | Abrir Menu Iniciar e Pesquisa (ex.: `SendInput` com tecla Windows / Win+S)? | Funciona nas builds testadas; comportamento documentado como não contratual; fallback de item oculto definido | 2–3 | RF-002, RF-022 |
| PoC-09 | Áudio: volume/mudo via `IAudioEndpointVolume`, eventos via `IMMNotificationClient`; troca de dispositivo? | Ler e alterar volume/mudo e refletir mudança externa em menos de 1 s; troca de saída resolvida por abertura de `ms-settings:sound` | 4 | RF-011 |
| PoC-10 | Rede: conectividade via `INetworkListManager` ou WinRT `NetworkInformation`? | Estado conectado/desconectado refletido em menos de 2 s após a mudança, sem polling de alta frequência | 4 | RF-011 |
| PoC-11 | Notificações e badges de terceiros? | Decisão registrada: viável (com identidade de pacote e consentimento) ou fora de escopo; sem leitura de badge alheio por API pública | pós-6 | RF-018 |
| PoC-12 | Ocultar a barra nativa de forma reversível (`SHAppBarMessage` `ABM_SETSTATE`/`ABS_AUTOHIDE` × `Shell_TrayWnd`)? | Barra restaurada em saída normal, crash simulado e `TaskbarCreated` em 100% dos casos do roteiro | 5 | RF-016; ADR-009 |
| PoC-13 | Miniaturas com `DwmRegisterThumbnail` em janela top-level própria convivendo com a janela Slint? | Miniatura ao vivo exibida sem roubar foco e sem flicker; custo de CPU/GPU medido | 5 | RF-019 |
| PoC-14 | Ícones da bandeja de terceiros? | Confirmar ausência de API pública; decisão de escopo registrada | 4 | RF-011 (escopo) |
| PoC-15 | Linux X11: janela dock, lista e ativação via EWMH? | Dock sem decoração, com reserva de área, lista e ativação de janelas em ao menos um gerenciador de janelas X11 | 7 | ADR-013; RF-023 |
| PoC-16 | Linux Wayland KDE Plasma: `wlr-layer-shell`, lista e ativação, `org_kde_kwin_blur`? | Posição e camada corretas; lista/ativação ou limite documentado; blur ativo | 7 | ADR-013; RF-023 |
| PoC-17 | Linux Wayland GNOME: limites do Mutter, XWayland, extensão do GNOME Shell? | Matriz de limites documentada; decisão sobre suporte degradado ou extensão | 7 | ADR-013; RF-023 |
| PoC-18 | Linux serviços: Desktop Entry + Icon Theme, áudio, rede, bateria, badges, autostart? | Cada serviço lido ou controlado em ao menos um ambiente; limites registrados | 7 | RF-023; ADR-013 |
| PoC-19 | `IShellDispatch4::ToggleDesktop` via windows-rs: a Dock (layered, topmost, toolwindow, noactivate) continua visível e interativa com a área de trabalho mostrada? O segundo clique restaura as janelas e o foco anterior? | Com 3+ janelas abertas (uma maximizada, uma minimizada): 1º clique mostra a área de trabalho e nenhum processo encerra; Dock visível e clicável (`WindowFromPoint` na Dock); 2º clique restaura as janelas que estavam visíveis, mantém a minimizada minimizada e devolve o foco à janela que o tinha (`GetForegroundWindow` antes/depois); sem roubo de foco pela Dock; repetido 20 vezes sem divergência | 1 (0.1.0) | RF-025 |
| PoC-20 | Mídia via GSMTC (`Windows.Media.Control`) num `.exe` sem pacote: ler a sessão atual (app, faixa, artista, estado, linha do tempo, capa) e segui-la por eventos, sem polling? | Sessão lida sem identidade de pacote; eventos `CurrentSessionChanged`/`MediaPropertiesChanged`/`PlaybackInfoChanged`/`TimelinePropertiesChanged` chegam sem polling; CPU e memória do watch medidos; comandos existem mas não rodam em teste | 4/5 | RF-027, RF-033 |

### 6.1 Resultados das PoCs executadas (17/dez/2026)

Ambiente: Windows 11 Pro build 26300 (Insider), 1920×1080, 100%, release, toolchain GNU (ADR-017). Os testes rodaram no desktop em uso pelo mantenedor, então os números refletem essa máquina. A decisão está no ADR-016.

| PoC | Resultado |
|---|---|
| PoC-01 (janela) | **Atendida**, com janela Win32 própria em vez de Slint: sem borda, topmost, fora da Alt+Tab e da barra, sem roubar foco (`MA_NOACTIVATE`), ancorada em `rcWork`. DPI 200% e `WM_DPICHANGED`: não medidos |
| PoC-02 (custo) | FemtoVG: 171 MB de working set (rejeitado). Dock layered + tiny-skia: 19,6 MB; com CC Slint software aberto: 30,8 MB. Desenho 2,0 ms/frame; CPU em repouso 0 ms nas amostras de ~9 s. Private Bytes inflados em 45,5 MB pelo RTSS injetado. Repouso de 10 min e GPU: não medidos |
| PoC-03 (click-through) | **Atendida**: pixel alfa 0 passa o clique à janela de trás; pixel de sombra (alfa > 0) captura, então a sombra é estreita |
| PoC-04 (backdrop) | **Inviável na janela layered**: `DWMWA_SYSTEMBACKDROP_TYPE` devolve S_OK, mas a janela fica cinza opaca. Vale o fallback tintado (ADR-008) |
| PoC-05 (ícones, parcial) | `SHIL_JUMBO` do `explorer.exe` em 256×256, alfa não premultiplicado; 100 extrações sem vazar GDI/USER |
| PoC-19 (ToggleDesktop) | `IShellDispatch4` existe no windows-rs 0.101. A Dock continua visível e clicável com o desktop mostrado (40/40 e 6/6), sem processo encerrado, e o estado das janelas foi restaurado em 40/40. Achados: (1) o estado "desktop mostrado" fica no Shell e não é consultável por essa API, então o botão é só toggle, sem estado próprio; ciclos de teste anteriores deixaram o estado invertido e minimizaram janelas do mantenedor; (2) a devolução do foco à janela anterior não foi provada; (3) **não rodar ToggleDesktop em teste automatizado na máquina do mantenedor** — fica para o teste manual |
| PoC-12 (barra nativa + AppBar, 16/dez/2026) | Código: `platform/windows/taskbar/mod.rs` e `appbar/mod.rs`, exercitados por um harness de rascunho que compila os módulos reais. Máquina: 2 monitores 1920×1080 (secundário em 1920,0), barra nos dois, auto-hide desligado (`ABM_GETSTATE` = 0), área de trabalho com 1032 px de altura. 7 ciclos ocultar/restaurar, cada um < 10 s, todos restaurados e verificados (auto-hide, `IsWindowVisible` nas duas barras, área de trabalho dos dois monitores). **A** (`ABM_SETSTATE` `ABS_AUTOHIDE`, documentado; a doc exige `hWnd`, passamos o da barra): libera a área de trabalho nos dois monitores na hora (1080), mas muda a preferência persistente do usuário e a barra ainda estava desenhada 3,7 s depois (causa não isolada). **B sozinho** (`ShowWindow(SW_HIDE)` em `Shell_TrayWnd`/`Shell_SecondaryTrayWnd`): a barra some, mas a área de trabalho continua 1032. **A+B**: as barras somem e a área fica livre nos dois monitores, desde que B venha ~1,5 s depois de A. Ocultar logo após A foi desfeito no secundário, porque o Explorer reexibe a barra secundária de forma assíncrona. **AppBar** (janela de teste própria, 64 px na borda inferior do principal): área de trabalho do principal 1016, do secundário 1080; `ABN_POSCHANGED` chegou 2×. Registrar a AppBar reexibiu a barra secundária; reaplicar B (1,5 s) resolveu. A Dock do mantenedor, em execução, subiu para cima da faixa (segue `rcWork`). **Encerramento forçado** (`TerminateProcess`) com A+B+AppBar: o Explorer liberou a faixa da AppBar morta em < 0,5 s, mas a barra principal continuou oculta e o auto-hide ligado (a secundária voltou sozinha). O arquivo de estado sobreviveu, e `repair_native_taskbar` restaurou tudo em 367 ms. Restauração normal verificada em 180–215 ms; a área de trabalho do secundário volta até ~1 s depois da do principal. **Ponta a ponta (17/dez/2026, `windock.exe` real ligado, cópia de teste com config e instância próprias, 2 ciclos):** barras ocultas ~2,1 s após iniciar; AppBar de 88 px (área de trabalho do principal 992); as janelas maximizadas do usuário no principal passaram a terminar em 1000 (992 + borda de 8 px), as do secundário ocuparam a altura toda; a Dock de teste ficou ancorada na faixa, rente à borda inferior; ao sair, AppBar removida e barra restaurada e verificada em ~0,8–1,1 s, arquivo de estado apagado. **NÃO PROVADO:** hover na borda inferior (sem mouse real), tecla Win/Iniciar com a barra oculta, reinício real do Explorer (`TaskbarCreated`), ligar/desligar ao vivo pelo Control Center (só pela config no início), `ABN_FULLSCREENAPP`, `WM_ENDSESSION`, DPI ≠ 100%, barra só no monitor principal |
| PoC-20 (mídia GSMTC, 16/dez/2026) | **Viável sem pacote.** `platform/windows/media.rs`, binário de teste debug sem identidade de pacote (`Package::Current` = `0x80073D54`), observação passiva em 2 execuções, nenhum comando enviado. `RequestAsync` + leitura da sessão em 17–20 ms numa thread sem `CoInitializeEx` (o windows-rs cai no MTA implícito); o watch roda numa thread MTA própria, e os handlers WinRT só postam mensagem. Campos lidos (só comprimentos registrados): app, faixa, artista, tocando, posição, duração, capa. Capa: 181–191 KB lidos em 48–49 ms e descartados. Primeiro snapshot do watch 4 ms após assinar. Janela de 30 s com música tocando: 7 e 13 snapshots; contagem crua da 2ª execução por evento: `CurrentSessionChanged` 0, `MediaPropertiesChanged` 2 (troca de faixa), `PlaybackInfoChanged` 0, `TimelinePropertiesChanged` 12. CPU: 0 e 1 tick do `GetProcessTimes` (0 e 15,6 ms em 30 s, ≤ 0,052% de um núcleo; resolução do contador). Memória do watch: +0,8 MB de working set e +0,3 MB privado; o primeiro uso de GSMTC (com capa) levou o processo de 9,8/2,7 MB para 22,7/50,4 MB (WS/privado), causa do salto privado não isolada (a PoC-02 viu o RTSS injetado inflar 45,5 MB). `agora − LastUpdatedTime`: 1,9–2,7 ms por evento, 149 ms na troca de faixa (inclui o salto para a thread do watch). **NÃO PROVADO:** 30 s sem evento (música pausada), troca de sessão entre apps e `PlaybackInfoChanged` (nenhum disparou), várias sessões, uso a partir de STA, comandos `play_pause`/`next`/`previous`, build release |
| PoC-13 (miniaturas, 17/dez/2026) | **Viável em janela layered.** `platform/windows/thumbnail.rs`: popup próprio `WS_EX_LAYERED` + `UpdateLayeredWindow` (topmost, toolwindow, noactivate, `MA_NOACTIVATE`), destino de `DwmRegisterThumbnail`. Teste `#[ignore]` `live_thumbnail_in_layered_popup`, 3 execuções, cada uma com a miniatura ao vivo de uma janela visível do mantenedor: o DWM desenha a miniatura por cima dos pixels do popup, e a captura de tela mostra o conteúdo real. Então o fundo do cartão é pintado opaco (alfa 0 deixaria o clique passar), e título e × ficam fora do retângulo da miniatura. Não foi preciso janela não layered. Foco: 200 ms após mostrar, `GetForegroundWindow` igual ao de antes (2/2), e o popup nunca ficou em primeiro plano. Na 1ª execução, que comparava só após ~2 s, o primeiro plano mudou; nas outras duas ficou `Shell_TrayWnd` → `Shell_TrayWnd` e `Chrome_WidgetWin_1` → `Chrome_WidgetWin_1` (outra janela do Chrome). Isso indica uso do PC pelo mantenedor durante o teste, não o popup. Custo (debug, 1 miniatura 336×179 de fonte 1236×662, 10 s visível × 10 s oculto, 2 execuções): CPU do processo 0,156–0,312 % de um núcleo visível e 0,000–0,312 % oculto (resolução do `GetProcessTimes`); working set 15,1 MB antes, 17,5 MB com o popup visível e 17,6 MB após ocultar (+2,5 MB, que inclui a criação da janela e da DIB). dwm.exe (`\Processo(dwm)\% tempo de processador`, 1 amostra/s): média de 26,5 % visível (9 amostras, 12–47 %) e 32,4 % oculto (10 amostras, 26–42 %). O ruído do uso real do PC domina, então o custo de GPU/DWM da miniatura **não é mensurável** nesta máquina. **NÃO PROVADO:** hover e clique com mouse real na Dock (o popup não foi aberto pelo `windock.exe`), flicker, miniatura de janela minimizada (o código mostra o cartão de fallback sem registrar), DPI ≠ 100 %, convívio com a janela do Control Center (Slint) aberta |
| PoC-11 (notificações, 16/dez/2026) | **Leitura viável sem pacote nesta máquina.** `platform/windows/notifications.rs`, binário de teste debug sem identidade de pacote (`Package::Current` = `0x80073D54`, `APPMODEL_ERROR_NO_PACKAGE`). `UserNotificationListener::Current()` funcionou; `GetAccessStatus()` = `Allowed` em MTA implícito (8 ms) e em STA. `RequestAccessAsync()` chamado **uma vez**, em STA: `Allowed` em 3,4 ms, **sem prompt**. O consentimento vem da opção global de privacidade do usuário (leitura do registro: `HKCU\…\CapabilityAccessManager\ConsentStore\userNotificationListener` = `Allow`, sem subchave por exe). `GetNotificationsAsync(Toast)` devolveu 1 aviso; só a contagem e o comprimento do nome do app foram registrados, nenhum conteúdo. **NÃO PROVADO:** comportamento com a opção desligada ou numa máquina nova (`Denied`/`Unspecified`) e se `RequestAccessAsync` mostra prompt nesse caso sem pacote; evento `NotificationChanged`; `windock.exe` em vez do binário de teste. Badge alheio continua sem API pública. Se a máquina nova negar: pacote esparso (identidade sem MSIX completo), MSIX, ou limitar a Ilha a avisos próprios. **17/dez/2026:** `NotificationChanged` falha sem pacote (`0x80070490`); a Ilha lê `GetNotificationsAsync` a cada 5 s numa thread própria, só com `island.enabled` e `island.show_notifications` (exceção ao ADR-007), pausada em tela cheia (`SHQueryUserNotificationState`) |

## Fontes

Consultadas em 16/dez/2026 (Microsoft Learn):

- https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type — `DWM_SYSTEMBACKDROP_TYPE`: mínimo Windows 11 build 22621.
- https://learn.microsoft.com/nl-nl/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute — `DWMWINDOWATTRIBUTE`: `DWMWA_SYSTEMBACKDROP_TYPE` suportado a partir da build 22621; a página também cita suporte adicional na build 26100 em atualização futura.
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate — `SHQueryUserNotificationState`.
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state — enumeração `QUERY_USER_NOTIFICATION_STATE`.

As demais APIs da seção 3 devem ter assinatura e requisitos conferidos na página oficial correspondente na Fase 1, antes de qualquer uso; até lá constam como candidatas.
