# Decisões de Arquitetura (ADR) — WinMcDock

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

Registro das decisões de produto e arquitetura. Tudo aqui é **planejado**: nenhuma decisão descreve código existente (não há código). Em divergência com outro documento, ADR **Aceita** prevalece.

WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## Índice

| ADR | Título | Status |
|---|---|---|
| ADR-001 | Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime | Aceita |
| ADR-002 | Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`) | Aceita |
| ADR-003 | Slint como framework de UI e licença do Slint | Aceita para o Control Center (ADR-016) · licença: proposta Royalty-free 2.0, aguarda o mantenedor |
| ADR-004 | Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/` | Aceita |
| ADR-005 | Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco | Aceita |
| ADR-006 | Observabilidade local com `tracing`; sem telemetria; log rotativo local | Aceita |
| ADR-007 | Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência | Aceita |
| ADR-008 | Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal | Aceita — PoC-04: backdrop inviável na janela layered; vale o fallback tintado |
| ADR-009 | Coexistência com a barra nativa; ocultação só opcional, reversível e restaurada em falha | Aceita |
| ADR-010 | Escolha do renderizador do Slint (FemtoVG × Skia/D3D × software) | Substituída por ADR-016 |
| ADR-011 | Distribuição: GitHub Releases; Windows EXE + ZIP, Linux AppImage + DEB + RPM; x64 primeiro, ARM64 depois; SHA-256 | Aceita (formatos) · Pendente (ferramenta do instalador EXE e assinatura de código) |
| ADR-012 | Modelo de threads: thread de UI (loop do Slint/winit) + thread de plataforma com loop de mensagens Win32 próprio + workers para trabalho bloqueante | Proposta — PoC-01/PoC-06 |
| ADR-013 | Adapter Linux: X11 e Wayland tratados como alvos distintos; estratégia por compositor (KDE Plasma, GNOME) | Proposta — Fase 7, PoC-15..18 |
| ADR-014 | CI/CD com GitHub Actions: matriz Windows + Linux, quality gates, empacotamento, checksums, release por tag SemVer | Proposta — implementação na Fase 1 (CI) e Fase 6 (release) |
| ADR-015 | Pipeline de ícones: extração na plataforma, normalização compartilhada no carregamento (Native/Rounded/Glass), cache; animação nunca reprocessa | Proposta — PoC-05 |
| ADR-016 | Renderização híbrida: Dock em janela Win32 layered desenhada na CPU (tiny-skia + ab_glyph); Control Center em Slint com renderizador software | Aceita (PoC-A/PoC-B, 17/dez/2026) |
| ADR-017 | Toolchain Rust `stable-x86_64-pc-windows-gnu` + MinGW (windres, dlltool) no lugar do MSVC | Aceita (ambiente do mantenedor sem Build Tools) |
| ADR-018 | Dependências de suporte: `thiserror` (erros tipados) e `tracing-subscriber` (log em arquivo) | Aceita |
| ADR-019 | Atualização iniciada pelo usuário via GitHub Releases (WinHTTP + CNG, sem crate nova) | Aceita (16/dez/2026) — repositório público na release; assinatura digital fica para depois |
| ADR-020 | Modo "barra principal": ocultar a barra nativa (auto-hide documentado + ocultar as janelas da barra, classes internas do Explorer) e reservar a faixa da Dock como AppBar | Aceita (16/dez/2026) — camada B como exceção; encerramento forçado aceito sem processo vigia |
| ADR-021 | Painéis próprios da bandeja (volume, rede, idioma) acima da pílula; troca da saída de áudio por `IPolicyConfig` (não documentada) como exceção, com recuo para `ms-settings:sound` | Aceita (17/dez/2026) — decisão do mantenedor: "Painéis próprios" |
| ADR-022 | Acessibilidade da Dock: provedor UI Automation próprio (interfaces cruas do `windows`) e modo de foco por teclado com `RegisterHotKey` | Aceita (17/dez/2026) — decisão do mantenedor: "Teclado + acessível" |

## Como registrar um ADR

1. Copie [`templates/TEMPLATE-adr.md`](templates/TEMPLATE-adr.md) e use o próximo número livre (`ADR-020`, `ADR-021`...). Números nunca são reaproveitados.
2. Preencha: Status · Data · Decisores · Requisitos afetados · PoCs relacionadas · Contexto · Decisão · Alternativas consideradas · Consequências · Validação · Revisitar quando.
3. Acrescente a linha no índice acima, no mesmo commit.
4. Aprovação: o mantenedor. Ponto sem decisão vira `[PRECISA ESCLARECER: pergunta]`, nunca escolha silenciosa.

Regras:

| Regra | Detalhe |
|---|---|
| Quando é obrigatório | Dependência ou serviço novo; mudança de camada ou de fronteira entre módulos; segundo framework de UI ou motor gráfico; API não documentada como caminho principal (proibida sem ADR) |
| Imutabilidade | ADR **Aceita** só muda por novo ADR que a **substitua**; o antigo passa a "Substituída por ADR-NNN" e permanece no arquivo |
| Status possíveis | Proposta · Pendente · Aceita · Rejeitada · Substituída por ADR-NNN |
| Proposta | Depende de PoC ou de escolha do mantenedor; não vale como contrato |
| Fonte da pendência | PoCs descritas em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) |

---

## ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime

- **Status:** Aceita (briefing de fundação + atualização de escopo, 16/dez/2026)
- **Data:** 16/dez/2026
- **Contexto:** O produto é uma dock flutuante que precisa de baixo consumo (RNF-001..004), inicialização rápida (RNF-005) e controle fino de janela. O Windows 11 é a primeira plataforma; Linux é desejado, mas sem presumir equivalência de capacidades.
- **Decisão:** Aplicação desktop nativa em Rust (edição 2024), multiplataforma desde a arquitetura. Windows 11 22H2+ x64 será implementado e validado primeiro; Linux (X11 e Wayland) entra na Fase 7. Nenhum runtime web.
- **Alternativas consideradas:** Electron; Tauri com WebView2; C++ com Win32/Qt; C# com WinUI. Rejeitadas por memória (runtime web), por perder portabilidade planejada ou por divergir da linguagem escolhida.
- **Consequências:** Dependência de crates em evolução; `unsafe` isolado em `platform/`; Windows 10 fica `[PRECISA ESCLARECER: suportar Windows 10 22H2 (fim de suporte da Microsoft em out/2025) em modo degradado, ou só Windows 11?]` (default proposto: só Windows 11).
- **Revisitar quando:** metas de memória se mostrarem inatingíveis na PoC-02, ou a Fase 7 invalidar o modelo multiplataforma.

## ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`)

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** O produto é uma única aplicação local; processos extras custam memória e complexidade.
- **Decisão:** Um processo, instância única, um crate `winmcdock` em `desktop/` com `lib.rs` e `[[bin]] name = "windock"`; módulos com fronteira clara (`application`, `core`, `presentation`, `animation`, `platform`, `config`, `icons`, `diagnostics`). Estrutura detalhada em [`ARCHITECTURE.md`](ARCHITECTURE.md).
- **Alternativas consideradas:** workspace com vários crates; processo auxiliar separado; serviço em segundo plano. Rejeitadas por complexidade e custo de IPC sem benefício medido.
- **Consequências:** Fronteiras aplicadas por convenção e revisão, não pelo compilador; dividir em crates fica possível depois, com novo ADR.
- **Revisitar quando:** tempo de compilação ou a necessidade de isolar `unsafe` justificar dividir em crates.

## ADR-003 — Slint como framework de UI e licença do Slint

- **Status:** Aceita para o Control Center (ADR-016, 17/dez/2026) · licença: proposta, aguarda o mantenedor
- **Data:** 16/dez/2026 · atualizada 17/dez/2026
- **Resultado das PoCs (17/dez/2026):** o Slint com FemtoVG/OpenGL custou 171 MB de working set e foi rejeitado para a Dock. Com `backend-winit` + `renderer-software` (sem GL), o Control Center convive com a Dock na mesma thread, troca tema em tempo de execução, tem AccessKit e navegação por Tab. A Dock não usa Slint (ADR-016). A licença proposta continua Royalty-free 2.0, com `AboutSlint` na página Sobre do Control Center, que agora existe na 0.1.0 (o escopo da 0.1.0 inclui Control Center básico).
- **Contexto:** O Slint é UI declarativa nativa com renderizadores leves. Uma PoC anterior (Slint 1.19.1) foi descartada e não é base. Licença tripla: GPLv3, Royalty-free 2.0 e comercial. A GPLv3 obrigaria o binário distribuído a ser GPL, conflitando com a intenção MIT; a Royalty-free 2.0 exige atribuição (`AboutSlint` em "Sobre" ou selo em página pública de download) e exclui uso embarcado.
- **Decisão (proposta):** Adotar o Slint se PoC-01 (janela e HWND), PoC-02 (custo), PoC-03 (click-through) e PoC-04 (backdrop) passarem. Licença: `[PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição]`. Default proposto: Royalty-free 2.0 + `AboutSlint` no painel de configurações "Sobre" + selo no README e na página de release. O código do WinMcDock continua MIT. No marco 0.1.0 não há painel de configurações (RF-015 é Fase 5); a atribuição proposta para essa versão é o selo Slint no README e na página da release — decisão dentro de [PRECISA ESCLARECER: qual licença do Slint usar e como cumprir a atribuição].
- **Alternativas consideradas:** winit direto com desenho próprio; janela Win32 própria + Direct2D/DirectComposition (plano B em [`STACK.md`](STACK.md)); outros toolkits Rust.
- **Consequências:** Atribuição obrigatória no produto e nas releases; dependência da evolução do Slint; feature de renderizador decidida no ADR-010.
- **Revisitar quando:** qualquer PoC bloqueante falhar, a licença mudar ou o custo de memória exceder a meta.

## ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** O domínio não pode depender de API de sistema; Windows e Linux têm capacidades diferentes.
- **Decisão:** `platform/mod.rs` define traits por área (superfície da Dock, janelas, apps e lançamento, ícones, monitores, controles do sistema, eventos) e uma estrutura `Capabilities` (cada recurso: Suportado / Degradado / Indisponível). O adapter Windows usa `windows` (windows-rs). `#[cfg(target_os)]` e `unsafe` ficam só em `platform/` (e na composição em `application/`). Despacho estático. Trait nasce quando a segunda implementação é planejada, com o mínimo de métodos.
- **Alternativas consideradas:** crate genérica multiplataforma; `dyn Trait` em tudo; `cfg` espalhado. Rejeitadas por esconder diferenças reais, custo de indireção e vazamento de plataforma.
- **Consequências:** A UI só oferece o que `Capabilities` declara (RF-022); a CI compila as camadas compartilhadas em Linux (RNF-019).
- **Revisitar quando:** a Fase 7 mostrar que uma trait não serve a um adapter.

## ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** A configuração é pequena, local e deve sobreviver a falhas (RNF-016).
- **Decisão:** `config.json` com campo de versão, via `serde`/`serde_json`; validação e migração por versão; gravação atômica (temporário no mesmo diretório + flush + rename/replace) mantendo `config.json.bak`. Sem banco. Caminhos: Windows `%APPDATA%\WinMcDock\`; Linux XDG Base Directory.
- **Alternativas consideradas:** SQLite; TOML; registro do Windows. Rejeitadas por dependência extra, legibilidade ou portabilidade.
- **Consequências:** Arquivo corrompido → restaurar do backup ou padrão, sem travar; schema evolui só por migração.
- **Revisitar quando:** o volume ou a concorrência de escrita deixar o JSON inadequado.

## ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** Diagnóstico sem violar privacidade (RNF-009, RNF-014).
- **Decisão:** `tracing` estruturado, arquivo de log local rotativo, nível configurável, sem telemetria nem envio remoto, sem dado pessoal desnecessário. Rotação: `tracing-appender` a avaliar.
- **Alternativas consideradas:** `log` + `env_logger`; telemetria remota opt-in. Rejeitadas por menor estrutura e por contrariar o modelo local-first.
- **Consequências:** Suporte depende de o usuário anexar o log voluntariamente.
- **Revisitar quando:** surgir necessidade de diagnóstico remoto (exigiria ADR e consentimento explícito).

## ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** CPU e GPU em repouso devem ficar próximas de zero (RNF-002, RNF-004, RNF-017).
- **Decisão:** Estado muda por eventos (plataforma → `core` → presentation); a UI redesenha só quando algo mudou; animação por tempo, com relógio ativo apenas durante animação; sem polling de alta frequência nem timers em repouso.
- **Alternativas consideradas:** loop de render contínuo a taxa fixa; polling periódico de janelas. Rejeitadas por consumo.
- **Consequências:** Toda integração precisa de fonte de evento (hook, mensagem, callback) ou polling de baixa frequência justificado.
- **Revisitar quando:** alguma integração não tiver evento utilizável.
- **Adendo:** Exceção aprovada pelo mantenedor em 17/dez/2026: leitura de notificações a cada 5 s para a Ilha, porque `NotificationChanged` falha sem pacote (0x80070490); desliga com a opção.

## ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal

- **Status:** Aceita (17/dez/2026). PoC-04: `DWMWA_SYSTEMBACKDROP_TYPE` devolve S_OK numa janela `WS_EX_LAYERED`, mas o retângulo inteiro fica cinza opaco, sem blur, e a transparência por pixel se perde. Na 0.1.0 o material é o fallback tintado (translúcido sem blur), e a capacidade `backdrop_blur` fica Degradado. Blur real exige outra composição (ex.: janela de fundo separada ou DirectComposition), a avaliar em nova PoC
- **Data:** 16/dez/2026
- **Contexto:** O efeito de vidro e o blur são requisito visual; o backdrop do DWM (`DWMWA_SYSTEMBACKDROP_TYPE`) exige Windows 11 build 22621+. APIs não documentadas de blur existem, mas não são contrato.
- **Decisão (proposta):** Usar apenas APIs documentadas (DWM, DirectComposition) como caminho principal; sem suporte, cair para fundo translúcido sem blur (degrada, não quebra). `SetWindowCompositionAttribute` não é caminho principal.
- **Alternativas consideradas:** blur próprio por captura do fundo; API não documentada. Rejeitadas por custo, fragilidade e política de APIs.
- **Consequências:** Aparência varia por build e por plataforma; Linux depende de protocolo do compositor (PoC-16).
- **Revisitar quando:** PoC-04 concluir ou a Microsoft documentar novo mecanismo.

## ADR-009 — Coexistência com a barra nativa; ocultação só opcional, reversível e restaurada em falha

- **Status:** Aceita
- **Data:** 16/dez/2026
- **Contexto:** Substituir o shell é arriscado; ocultar a barra nativa pode deixar o usuário sem barra se o app cair.
- **Decisão:** Por padrão a Dock coexiste com a barra nativa e o Explorer. Ocultar a barra é opcional (RF-016), reversível, restaurada em saída normal, falha e `TaskbarCreated`. Exclusivo do Windows.
- **Alternativas consideradas:** substituir o shell; ocultar por padrão. Rejeitadas por risco e por violar RNF-008.
- **Consequências:** Exige mecanismo de restauração robusto (PoC-12) antes de qualquer ocultação.
- **Revisitar quando:** PoC-12 mostrar que a ocultação não é segura.

## ADR-010 — Escolha do renderizador do Slint (FemtoVG × Skia/D3D × software)

- **Status:** Substituída por ADR-016 (17/dez/2026)
- **Data:** 16/dez/2026
- **Contexto:** O Slint oferece FemtoVG (OpenGL, padrão), Skia (no Windows pode usar Direct3D), Skia software e software. Contexto GPU pode estourar a meta de 20–50 MB (RNF-001).
- **Decisão:** Pendente. Critérios: memória e CPU/GPU em repouso e animando a 60/120/144 Hz, qualidade de transparência, tamanho do binário, manutenção. Um renderizador por vez.
- **Alternativas consideradas:** as quatro opções acima.
- **Consequências:** Bloqueia a meta de memória até a PoC-02.
- **Revisitar quando:** PoC-02 estiver concluída.

## ADR-011 — Distribuição: GitHub Releases; Windows EXE + ZIP, Linux AppImage + DEB + RPM; x64 primeiro, ARM64 depois; SHA-256

- **Status:** Aceita (formatos) · Pendente (ferramenta do instalador EXE e assinatura de código)
- **Data:** 16/dez/2026
- **Contexto:** Sem loja, sem conta, sem nuvem de terceiros além do repositório.
- **Decisão:** Canal único: GitHub Releases. Windows: instalador EXE + ZIP portátil. Linux: AppImage + DEB + RPM. x64 primeiro, ARM64 depois. `SHA256SUMS` para cada artefato. Ferramenta do instalador (Inno Setup, WiX/Burn, NSIS) e assinatura: pendentes `[PRECISA ESCLARECER: assinar binários? com qual certificado?]`.
- **Alternativas consideradas:** Microsoft Store/MSIX; winget; Flatpak/Snap. Fora do escopo inicial; podem virar ADR futuro.
- **Consequências:** Sem assinatura, SmartScreen e antivírus podem alertar.
- **Revisitar quando:** decidir assinar, ou ampliar canais.

## ADR-012 — Modelo de threads: thread de UI (loop do Slint/winit) + thread de plataforma com loop de mensagens Win32 próprio + workers para trabalho bloqueante

- **Status:** Proposta — PoC-01/PoC-06
- **Data:** 16/dez/2026
- **Contexto:** A UI nunca pode bloquear em chamada de SO (RNF-006); hooks e mensagens do shell exigem loop de mensagens.
- **Decisão (proposta):** Thread de UI (loop do Slint/winit, único dono dos objetos Slint); thread de plataforma com loop `GetMessageW` próprio e janela oculta para hooks e mensagens do sistema; workers para trabalho bloqueante (ícones, `ShellExecuteExW`), com COM inicializado por thread. Comunicação por canais; para a UI, `slint::invoke_from_event_loop`.
- **Alternativas consideradas:** tudo na thread de UI; async runtime. Rejeitadas por risco de bloqueio e custo.
- **Consequências:** Sincronização cuidadosa; revisão obrigatória de código com threads e `unsafe`.
- **Revisitar quando:** PoC-01 ou PoC-06 mostrar incompatibilidade com o loop do winit.

## ADR-013 — Adapter Linux: X11 e Wayland tratados como alvos distintos; estratégia por compositor (KDE Plasma, GNOME)

- **Status:** Proposta — Fase 7, PoC-15..18
- **Data:** 16/dez/2026
- **Contexto:** X11 e Wayland diferem radicalmente em posicionamento, lista de janelas e ativação; GNOME (Mutter) e KDE Plasma divergem em protocolos.
- **Decisão (proposta):** Tratar X11 e Wayland como alvos distintos, com estratégia por compositor (KDE Plasma, GNOME). Suporte degradado é aceitável e deve ser declarado em `Capabilities`; nada é presumido equivalente ao Windows.
- **Alternativas consideradas:** só X11/XWayland; extensão obrigatória do GNOME Shell. Avaliadas na Fase 7.
- **Consequências:** Matriz de compatibilidade em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) é preenchida pelas PoCs.
- **Revisitar quando:** PoC-15..18 concluírem.

## ADR-014 — CI/CD com GitHub Actions: matriz Windows + Linux, quality gates, empacotamento, checksums, release por tag SemVer

- **Status:** Proposta — implementação na Fase 1 (CI) e Fase 6 (release)
- **Data:** 16/dez/2026
- **Contexto:** Evitar vazamento de dependência do Windows e garantir release verificável (RNF-019, RNF-020).
- **Decisão (proposta):** Matriz `windows-latest` + `ubuntu-latest` (ARM64 depois, conforme runners); fmt, clippy, test, build release com `--locked`; empacotamento; `SHA256SUMS`; release por tag `vX.Y.Z` (SemVer), rascunho revisado pelo mantenedor antes de publicar. `cargo-deny`/`cargo-audit` a avaliar.
- **Alternativas consideradas:** CI local; outro provedor. Rejeitadas por ausência de runners por plataforma e por custo.
- **Consequências:** Segredos de assinatura (se houver) exigem política própria.
- **Revisitar quando:** runners ARM64 ficarem disponíveis ou o tempo de CI crescer.

## ADR-015 — Pipeline de ícones: extração na plataforma, normalização compartilhada no carregamento (Native/Rounded/Glass), cache; animação nunca reprocessa

- **Status:** Proposta — PoC-05
- **Data:** 16/dez/2026
- **Contexto:** Preservar a identidade dos apps, padronizar visual (Native, Rounded, Glass) e não reprocessar durante animação.
- **Decisão (proposta):** A plataforma extrai o maior bitmap disponível; o módulo `icons` normaliza uma vez por (app, estilo, tamanho em px físico, tema); cache em memória (LRU) e em disco; a UI só desenha bitmaps prontos (a magnificação reduz, nunca amplia além do bitmap). Normalização: detecta área útil, preserva proporção, padding adaptativo, fundo squircle só em Rounded e Glass, nunca corta nem distorce o logotipo. Glass depende de validação.
- **Alternativas consideradas:** normalizar a cada quadro; estilo único. Rejeitadas por custo e por perda de opção.
- **Consequências:** Invalidação de cache ao trocar estilo, tema, DPI ou ícone do app.
- **Revisitar quando:** PoC-05 mostrar limite de qualidade (apps empacotados, DPI).

## ADR-016 — Renderização híbrida: Dock em janela Win32 layered desenhada na CPU; Control Center em Slint com renderizador software

- **Status:** Aceita
- **Data:** 17/dez/2026
- **Decisores:** orquestrador (Opus) com base nas PoC-A e PoC-B; mantenedor revisa no teste local
- **Requisitos afetados:** RF-001, RF-002, RF-006, RF-015, RF-025, RNF-001..004, RNF-017
- **PoCs relacionadas:** PoC-01, PoC-02, PoC-03, PoC-04 (executadas como PoC-A/PoC-B em 17/dez/2026; Windows 11 build 26300 Insider, 1920×1080, 100%)
- **Contexto:** a meta de memória da Dock é 20–50 MB. O Slint com FemtoVG mediu 171 MB de working set. A Dock precisa de alfa por pixel (clique atravessando a área transparente), não pode roubar foco e deve ficar visível com a área de trabalho mostrada.
- **Decisão:**
  - **Dock:** janela própria `WS_POPUP` com `WS_EX_LAYERED|TOPMOST|TOOLWINDOW|NOACTIVATE`, alimentada por `UpdateLayeredWindow` com DIB BGRA premultiplicado. Desenho na CPU com `tiny-skia` (BSD-3-Clause) e texto com `ab_glyph` (Apache-2.0/MIT), usando a fonte do sistema em tempo de execução, sem redistribuí-la. Sem contexto de GPU. Contrato: trait `DockSurface` em `platform/`.
  - **Control Center:** Slint 1.19.1 com `backend-winit` + `renderer-software` (sem OpenGL, Skia ou wgpu) + `accessibility`. É criado sob demanda e, ao fechar, faz `hide()` e solta o handle.
  - As duas UIs rodam na thread de UI, dentro de `slint::run_event_loop_until_quit`. A janela da Dock recebe as mensagens pelo despacho do winit, e a animação usa `slint::Timer` só enquanto há animação ativa (ADR-007).
- **Medido nas PoCs:**
  - Dock só: working set 19,6 MB.
  - Dock + CC aberto: 30,8 MB. Após fechar: 30,1 MB.
  - 4 ciclos abrir/fechar estáveis (GDI 48, USER 16).
  - Desenho completo 2,0 ms/frame (p95 2,4) em 930×131; `UpdateLayeredWindow` 0,04 ms; hover a 60 fps.
  - CPU em repouso: 0 ms nas amostras de ~9 s.
  - Clique atravessa pixel alfa 0; o clique na Dock não muda o foreground; a Dock continua visível com `ToggleDesktop`.
  - Private Bytes de 52 MB, dos quais 45,5 MB são do `RTSSHooks64.dll` (RivaTuner) injetado no processo: medir de novo com o RTSS fechado.
- **Alternativas consideradas:**
  - Slint para a Dock com FemtoVG: rejeitada (memória).
  - Slint software para a Dock: rejeitada, porque não garante alfa por pixel com click-through numa janela layered.
  - Direct2D/DirectComposition: mais complexo, sem ganho medido na 0.1.0.
  - Dois frameworks de UI: aceito como exceção à regra "um framework de UI por vez", porque a Dock não usa framework, só um rasterizador.
- **Consequências:**
  - Dois caminhos de desenho, com tokens da Dock em Rust (`presentation/tokens.rs`) e do CC em `global Tokens` do Slint, ambos derivados do DESIGN.md.
  - Pixels de sombra com alfa > 0 capturam clique, então a sombra é estreita.
  - O `show()` do CC não ganha o primeiro plano sozinho: a abertura vem da bandeja ou da segunda instância, que têm direito de foreground.
  - Os `Switch`/`Slider` do std-widgets ignoram o accent, então o CC usa componentes próprios.
- **Validação:** benchmark de memória e CPU em repouso de 10 min (RNF-001/002) e DPI 200% ainda não medidos. Medir na Fase 7 do plano e no teste local do mantenedor.
- **Revisitar quando:** memória medida sem RTSS passar de 50 MB, ou quando houver blur real viável (ADR-008).

## ADR-017 — Toolchain Rust `stable-x86_64-pc-windows-gnu` + MinGW no lugar do MSVC

- **Status:** Aceita
- **Data:** 17/dez/2026
- **Contexto:** a máquina do mantenedor não tem o Visual Studio Build Tools; o `link.exe` no PATH é o do Git. O alvo MSVC falha no link.
- **Decisão:**
  - `desktop/rust-toolchain.toml` fixa `stable-x86_64-pc-windows-gnu` (rustc 1.100.1).
  - O MinGW 16.2.0 (Scoop, nível de usuário) fornece `dlltool` (raw-dylib do windows-rs), `gcc` e `windres`. O `windres` embute o ícone e o manifest (asInvoker, supportedOS Win10/11, PerMonitorV2) pelo `build.rs`, sem dependência extra.
  - O exe resultante importa só DLLs do sistema (UCRT `api-ms-win-crt-*`, kernel32, user32 etc.), então o ZIP portátil é viável.
- **Alternativas consideradas:** instalar o VS Build Tools (decisão do mantenedor, não tomada); `embed-resource` (funciona, mas o `windres` quebra com espaço no caminho e exigiria `CARGO_TARGET_DIR` fora do repo).
- **Consequências:**
  - O build exige o MinGW no PATH.
  - A CI futura precisa do mesmo alvo, ou de MSVC com um `build.rs` alternativo.
  - O manifest já declara PerMonitorV2, então chamada de DPI awareness em runtime devolve `E_ACCESSDENIED` (esperado).
- **Revisitar quando:** o mantenedor instalar o Build Tools, ou a CI exigir MSVC.

## ADR-018 — Dependências de suporte: `thiserror` e `tracing-subscriber`

- **Status:** Aceita
- **Data:** 17/dez/2026
- **Contexto:** a fundação precisa de erros tipados por módulo e de log em arquivo (ADR-006).
- **Decisão:**
  - `thiserror` 2 (MIT/Apache-2.0): derive de `Error`/`Display` sem código manual.
  - `tracing-subscriber` 0.3 (MIT), só com as features `fmt` e `std`: sem `env-filter`, `regex` nem `ansi`. A rotação de arquivo é própria (`diagnostics`), sem `tracing-appender`.
- **Alternativas consideradas:** erros escritos à mão (mais código, sem ganho); `tracing-appender` (dependência a mais para uma rotação simples).
- **Consequências:** duas dependências pequenas e permissivas; a auditoria de licenças antes da release confere a árvore inteira.
- **Revisitar quando:** a rotação própria não bastar.

## ADR-019 — Atualização iniciada pelo usuário via GitHub Releases

- **Status:** Aceita pelo mantenedor em 16/dez/2026, ciente de que SHA-256 prova integridade e não autoria enquanto os binários não forem assinados.
- **Data:** 16/dez/2026
- **Decisores:** mantenedor (aprova); orquestrador (Opus) redigiu
- **Requisitos afetados:** RF-034 (novo), RF-024, RNF-008, RNF-009, RNF-018, RNF-020
- **PoCs relacionadas:** nenhuma. A prova está nos testes de `desktop/src/core/update/mod.rs` e `desktop/src/platform/windows/updater/mod.rs`.
- **Contexto:**
  - O mantenedor pediu que a cópia baixada se atualize no próprio lugar quando ele publicar uma release (16/dez/2026).
  - O `CLAUDE.md` (§4, §11, §17) proíbe atualização automática silenciosa e chamada de rede não pedida. O RNF-009 diz que nenhum dado sai da máquina, e o RNF-018 pede o app 100% offline.
  - O ZIP portátil (ADR-011) tem um único arquivo útil: `windock.exe` já embute ícone, manifest, UI do Slint e traduções (`build.rs`). Nada é lido de arquivo ao lado do exe.
- **Decisão:**
  - **Só por pedido do usuário.**
    - Botão "Verificar atualizações" em Control Center → Sobre.
    - Opção "Verificar ao abrir", desligada por padrão.
    - Nada é baixado nem instalado sem o clique em "Atualizar".
    - Essa verificação é a única exceção ao RNF-009/RNF-018. Ela só acontece quando o usuário pede, e o GitHub recebe apenas o que o HTTPS exige: o IP e o User-Agent genérico `WinMcDock-Updater`. O app não envia ID, versão do Windows, nome de máquina nem telemetria. Sem rede, o app funciona igual e a verificação só informa a falha.
  - **Fonte:** `GET https://api.github.com/repos/Victorkaue333/WinMcDock/releases/latest`, sem autenticação. Dono e repositório ficam em uma constante só (`core::update::GITHUB_OWNER`/`GITHUB_REPO`).
  - **Contrato de assets da release** (complementa o ADR-011 e o ADR-014):
    - `WinMcDock-<versão>-windows-x64.zip`: download manual (ADR-011).
    - `windock.exe`: o exe cru, terceiro asset, usado só pelo updater. Assim o updater não precisa descompactar nem de crate de ZIP. O "EXE" do ADR-011 é o instalador, que é outro artefato.
    - `SHA256SUMS`: uma linha `sha256  nome` por asset, **incluindo `windock.exe`**. O pipeline do ADR-014 precisa gerar essa linha.
    - Tag `vX.Y.Z` (SemVer). A release precisa estar publicada, não em rascunho. O `releases/latest` ignora rascunho e pré-release.
  - **Validação** (`core/update.rs`, puro e testado):
    - SemVer 2.0 completo, com precedência de pré-release.
    - Só oferece versão **estritamente maior** que a atual: sem downgrade nem reinstalação.
    - URL de asset aceita só com o prefixo `https://github.com/Victorkaue333/WinMcDock/releases/download/`.
    - Tamanho declarado entre 1 byte e o teto: exe 64 MiB, `SHA256SUMS` 64 KiB, JSON 1 MiB.
    - Linha do `SHA256SUMS` exata para `windock.exe`. Linha malformada ou repetida é recusada.
    - O link "Ver novidades" é montado a partir da tag, nunca copiado da resposta.
  - **Rede** (`platform/windows/updater.rs`):
    - WinHTTP do sistema, com proxy automático.
    - Timeouts: 10 s para resolver e conectar, 30 s para enviar e receber.
    - Só HTTPS, porta 443, certificado validado pelo sistema.
    - O teto de tamanho vale durante o streaming, não pelo `Content-Length`.
    - Respostas tratadas: 403/429 como limite de taxa, 404 como "nenhuma release" e outros códigos como erro.
    - As chamadas bloqueiam, então rodam num worker (ADR-012).
  - **Integridade:**
    - Baixa o `SHA256SUMS` e depois o exe para `windock.new.exe`, ao lado do exe atual.
    - Confere o tamanho e o SHA-256, calculado pelo CNG (`BCRYPT_SHA256_ALG_HANDLE`) a partir do arquivo em disco.
    - Qualquer falha apaga o arquivo parcial.
  - **Troca no lugar:**
    - Antes de baixar, uma sonda testa a escrita na pasta. Se a pasta não aceita escrita (Program Files, por exemplo), o resultado é `NotWritable`, e a UI oferece abrir a página da release para o download manual.
    - Passos: `windock.exe` → `windock.old.exe` (o Windows permite renomear o exe em execução); `windock.new.exe` → `windock.exe`; o novo processo inicia com `--after-update=<pid antigo>`; o processo antigo sai.
    - Se o segundo rename ou o início do novo processo falhar, o app renomeia `windock.old.exe` de volta. Se até essa volta falhar, o erro `RollbackFailed` avisa que a versão anterior está em `windock.old.exe`.
    - Não precisa de administrador.
  - **Ligação pendente** (arquivos de outros donos; pedido de contrato):
    - `application/mod.rs`: com `--after-update=<pid>`, chamar `wait_for_exit(pid, 10 s)` **antes** de `acquire_single_instance`. Sem isso, o novo processo vê o mutex do antigo e sai.
    - Remover `*.old.exe` com `cleanup_after_update` só depois que a Dock aparecer.
    - `config/schema.rs`: `updates.check_on_start`, padrão `false`.
    - UI em Sobre, com versão atual, estado e botões.
  - **Sem dependência nova:** só as features `Win32_Networking_WinHttp` e `Win32_Security_Cryptography` do `windows` (ADR-004), mais `serde_json` (ADR-005).
- **Alternativas consideradas:**

  | Alternativa | Vantagens | Desvantagens | Motivo da rejeição |
  |---|---|---|---|
  | Exe cru + `SHA256SUMS` via WinHTTP/CNG | Sem crate nova; sem unzip; troca atômica por rename | Um asset a mais por release | (escolhida) |
  | Baixar o ZIP e extrair (crate `zip`) | Um asset só | Crate nova (ADR), superfície de parsing de arquivo compactado (zip-slip) | Custo e risco sem ganho |
  | Extrair o ZIP pelo Shell (`IShellDispatch::CopyHere`) | Sem crate | Assíncrono, sem erro confiável, pode mostrar diálogo | Não dá para garantir rollback |
  | Crate de updater (`self_update`) | Pronto | Traz `reqwest`/TLS próprio e várias dependências | Contra §12 e o orçamento de binário |
  | Verificação automática ligada por padrão | Usuário fica atualizado sem pensar | Chamada de rede não pedida | Proibida pelo CLAUDE.md §17 |
  | Só link para a página da release | Zero código | Não atende o pedido do mantenedor | Fica como fallback (pasta sem escrita) |

- **Consequências:**
  - Positivas: atualização em um clique na cópia portátil, sem administrador e com rollback. O caminho do autostart (RF-014) não muda, porque o exe fica no mesmo lugar.
  - Negativas: o pipeline de release publica um asset a mais. O repositório precisa ser público. O app passa a ter um caminho de rede, que precisa de revisão de segurança a cada mudança.
  - Se aceito, o `CLAUDE.md` §4/§11/§17 e o `SECURITY.md` ganham a exceção "verificação de atualização iniciada pelo usuário", e o RNF-009/RNF-018 ganham uma nota.
- **Riscos:**

  | Risco | Impacto | Mitigação |
  |---|---|---|
  | **Integridade não é autenticidade.** Sem assinatura de código, quem controlar a conta do GitHub publica um exe e um `SHA256SUMS` que conferem | Alto | Futuro: Authenticode, ou minisign com chave pública embutida no exe, verificados antes do rename. Até lá: 2FA na conta, release em rascunho revisado (ADR-014), e o usuário sempre confirma |
  | MITM ou proxy corporativo | Médio | TLS com validação do sistema e HTTPS → HTTP nunca seguido. O prefixo de URL fixo vale só para o primeiro pedido, porque o GitHub responde 302 para `release-assets.githubusercontent.com` e o WinHTTP segue o redirecionamento HTTPS. O SHA-256 cobre o resto |
  | Repositório privado na release | Bloqueia | A API devolve 404, e a UI mostra "nenhuma release". O mantenedor confirmou (16/dez/2026) que o repositório será público na release. |
  | Limite de 60 req/h por IP sem autenticação | Baixo | Só sob pedido; 403/429 mostram "tente mais tarde" |
  | Antivírus segura o exe recém-baixado e o rename falha | Médio | Rollback automático; o usuário tenta de novo. NÃO PROVADO |
  | A versão nova quebra ao iniciar | Médio | `windock.old.exe` só é apagado depois que a Dock aparece. Rollback automático por falha pós-início fica fora desta decisão |
  | ARM64 no futuro | Baixo | Asset com nome por arquitetura (`windock-arm64.exe`) num ADR futuro |

- **Validação:**

  | Prova | Tipo | Resultado |
  |---|---|---|
  | SemVer, seleção de asset, URL, `SHA256SUMS`, flag de relaunch | teste unitário (`core/update.rs`) | 12 testes verdes (16/dez/2026) |
  | SHA-256 por CNG (vetores FIPS, 1 milhão de "a") | teste | verde |
  | Troca, rollback, falha de início (exe inválido), limpeza; renomear um exe **em execução** (cópia do binário de teste) | teste em pasta temporária | 8 testes verdes, incluindo o rename do exe em execução e a espera pelo PID |
  | Chamada real à API | teste `#[ignore]` | rodado 1 vez: HTTP 404, tratado como "nenhuma release". O repositório está privado ou ainda sem release. O parse de uma resposta 200 real continua NÃO PROVADO (coberto por fixture) |
  | Download real de asset (redirecionamento 302) e fluxo completo com release publicada, antivírus ativo, handoff do single-instance e UI | teste manual do mantenedor | pendente |

- **Revisitar quando:** houver assinatura de código (ADR-011), ARM64, instalador EXE (que exige outro caminho de update), ou quando o GitHub mudar a API de releases.

## ADR-020 — Modo "barra principal": ocultar a barra nativa e reservar a faixa da Dock como AppBar

- **Status:** Aceita pelo mantenedor em 16/dez/2026. Código em `platform/windows/taskbar.rs` e `platform/windows/appbar.rs`; a ligação à config e à UI segue esta decisão.
- **Data:** 16/dez/2026
- **Decisores:** mantenedor (aprova); agente de plataforma (Opus) redigiu
- **Requisitos afetados:** RF-016, RF-001, RNF-008; complementa o ADR-009 sem substituí-lo
- **PoCs relacionadas:** PoC-12 (resultado em [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md), seção 6.1)
- **Contexto:**
  - O mantenedor pediu (16/dez/2026) a opção "Usar a WinMcDock como barra principal", como no Doca: a barra nativa some enquanto a Dock roda e sempre volta.
  - Hoje a Dock fica acima da barra nativa (ancorada em `rcWork`), o que parece sobreposição.
  - O ADR-009 exige que a ocultação seja opcional e reversível, e que a barra seja restaurada em saída normal, falha e `TaskbarCreated`.
  - A seção 5 da PLATFORM-INTEGRATION proíbe classes internas do Explorer como caminho principal.
- **Decisão:**
  1. Opção desligada por padrão (`behavior.hide_native_taskbar = false`). Desligada, nada do sistema é tocado.
     - **Nota (17/dez/2026): padrão ligado por decisão do mantenedor.** `behavior.hide_native_taskbar` passa a `true`: primeira execução e config antiga sem a chave ocultam a barra ao iniciar; config que diz `false` continua desligada. Os caminhos de restauração do item 5 não mudam.
  2. Caminho documentado: `SHAppBarMessage(ABM_SETSTATE, ABS_AUTOHIDE)`. Ele libera a área de trabalho em todos os monitores. Como muda uma preferência persistente do usuário, o estado original é gravado num arquivo **antes** de ocultar, e o arquivo nunca é sobrescrito.
  3. Camada adicional (a exceção que este ADR pede): `ShowWindow(SW_HIDE)` nas janelas `Shell_TrayWnd` e `Shell_SecondaryTrayWnd`, buscadas por `FindWindow` a cada uso e nunca guardadas. Sem ela, o auto-hide mostra a barra quando o mouse toca a borda inferior, justamente onde está a Dock. Fica atrás de capacidade: Unavailable sem `Shell_TrayWnd`; Degraded só com auto-hide. Não há injeção, hook nem escrita no Explorer.
  4. A Dock reserva a sua faixa como AppBar documentada na borda inferior do monitor principal (`ABM_NEW`/`ABM_QUERYPOS`/`ABM_SETPOS`, tratando `ABN_POSCHANGED` e `ABN_FULLSCREENAPP`), de modo que janelas maximizadas parem acima dela. Os outros monitores ficam sem barra e com a área inteira.
  5. Restauração (ordem: `ABM_REMOVE`, depois a barra):
     - `Drop` do guard (saída normal, opção desligada);
     - `restore_native_taskbar_now`/`remove_appbar_now` no hook de panic e em `WM_ENDSESSION`;
     - no início seguinte, `repair_native_taskbar` lê o arquivo de estado (cobre encerramento forçado e queda de energia);
     - `windock.exe --restore-taskbar` como reparo manual, que o desinstalador também deve chamar (ADR-011).
- **Alternativas consideradas:**
  - Só A (auto-hide): documentado, mas a barra aparece no hover sobre a Dock e ainda estava desenhada 3,7 s depois na PoC-12.
  - Só B: não libera a área de trabalho (ficou 1032).
  - `ITaskbarList2::MarkFullscreenWindow`: só vale com a janela ativa, e a Dock nunca se ativa.
  - Gravar `StuckRects3` no registro: formato não documentado.
  - Substituir o shell: rejeitado pelo ADR-009.
- **Consequências:**
  - A PoC-12 mediu que, após `TerminateProcess`, o Explorer libera a faixa da AppBar em < 0,5 s, mas a barra **principal continua oculta** (sem hover) até o próximo início da Dock ou o `--restore-taskbar`. Isso contraria "Dock parada = barra visível".
  - Cada ocultação ou mudança da AppBar exige reaplicar B depois de ~1,5 s, porque o Explorer reexibe a barra secundária de forma assíncrona. A chamada bloqueia, então roda fora da thread de UI.
  - As classes internas podem mudar numa atualização do Windows. Nesse caso cai para Degraded (só auto-hide), não para estado inconsistente.
  - Encerramento forçado: o mantenedor aceitou (16/dez/2026) a barra principal oculta até o próximo início da Dock ou o `--restore-taskbar`. Sem processo vigia, mantendo o ADR-002 (processo único).
  - Camada B: o mantenedor aceitou (16/dez/2026) as classes internas do Explorer como exceção à seção 5 da PLATFORM-INTEGRATION, sempre atrás de capacidade e com recuo para só auto-hide (Degraded).
- **Validação:** PoC-12 (7 ciclos, todos restaurados e verificados). Testes unitários do arquivo de estado. Teste `#[ignore]` `integration_kill_then_repair` (encerramento forçado + reparo) para rodar à mão. NÃO PROVADO: hover, tecla Win, reinício real do Explorer, janela maximizada, `ABN_FULLSCREENAPP`, `WM_ENDSESSION`.
- **Revisitar quando:** uma build do Windows mudar as classes da barra, a Microsoft documentar um jeito de ocultar a barra, ou a Dock ganhar suporte a vários monitores.

## ADR-021 — Painéis próprios da bandeja; troca da saída de áudio por `IPolicyConfig` como exceção

- **Status:** Aceita pelo mantenedor em 17/dez/2026 (escolha "Painéis próprios (Recomendado)").
- **Data:** 17/dez/2026
- **Decisores:** mantenedor (aprova); agente tray-panels (Opus) redigiu
- **Requisitos afetados:** RF-011, RF-022, RNF-008; exceção à seção 4 do `CLAUDE.md` e à seção 5 da PLATFORM-INTEGRATION, como a camada B do ADR-020
- **PoCs relacionadas:** PoC-09 (áudio), PoC-10 (rede)
- **Contexto:**
  - A pílula da Dock é `^ | rede | volume | idioma`. O clique abria os painéis do Windows (por atalho de teclado), que ancoram no lugar da barra nativa. Com a barra oculta (ADR-020), eles abrem fora da Dock e parecem quebrados (relato do mantenedor, 17/dez/2026).
  - O mantenedor quer painéis desenhados pela própria Dock, logo acima do segmento clicado, como no Doca: volume com a lista de fones e caixas de som, Wi-Fi, Bluetooth e idioma.
  - Trocar o dispositivo de saída padrão não tem API pública. A única forma usada por apps de terceiros (EarTrumpet, SoundSwitch, AudioDeviceCmdlets) é a interface não documentada `IPolicyConfig`.
- **Decisão:**
  1. Volume, rede e idioma abrem painéis próprios: popup layered desenhado na CPU com tiny-skia (ADR-016), centrado acima do segmento, a 10 DIP da cápsula, preso à área de trabalho, na Dock principal ou na cópia do outro monitor. Um painel por vez. Fecha com novo clique no segmento, clique em outro ponto da Dock, Esc ou perda do primeiro plano. Ao contrário da Dock, o painel **se ativa** ao abrir, como os painéis do Windows: o usuário acabou de clicar na Dock, então `SetForegroundWindow` é permitido; Esc e as setas chegam a ele, e a perda de ativação (`WM_ACTIVATE`/`WA_INACTIVE`) substitui um hook global. A janela que tinha o foco o recebe de volta ao fechar por Esc ou novo clique.
  2. APIs documentadas: lista de saídas por `IMMDeviceEnumerator` com nomes amigáveis, atualizada por `IMMNotificationClient` sem polling. Wi-Fi pela Native Wifi API (`WlanEnumInterfaces`, `WlanGetAvailableNetworkList`, `WlanScan`, `WlanConnect` com perfil salvo, `WlanRegisterNotification`). Rádios Wi-Fi e Bluetooth por `Windows.Devices.Radios` (sem admin). Idioma por `GetKeyboardLayoutList` e `WM_INPUTLANGCHANGEREQUEST` postado à janela em primeiro plano. Rede sem senha salva ou com portal abre `ms-availablenetworks:`; a Dock não pede senha.
  3. **Exceção:** a troca da saída padrão usa `IPolicyConfig::SetDefaultEndpoint` (CLSID `870af99c-171d-4f9e-af0d-e63df40c2bc9`, IID `f8679f50-850a-41cf-9c72-430f290290c8`, 11º método depois de `IUnknown`) para os três papéis (console, multimídia, comunicações). Fica atrás da capacidade `output_device_switch`: Degradado quando a classe e a interface existem (probe só cria o objeto, nunca chama), Indisponível caso contrário. Qualquer falha abre `ms-settings:sound` e é registrada sem nome nem id do dispositivo. Sem admin, sem injeção, sem escrita no registro.
  4. Ícones ocultos (`^`) continuam no painel do Windows, reposicionado acima da seta (outro agente). O aviso de volume (HUD) e a roda sobre o volume ficam como estão.
  5. Features novas do crate `windows` (nenhuma crate nova): `Devices_Radios`, `Foundation_Collections`, `Win32_NetworkManagement_WiFi`, `Win32_NetworkManagement_Ndis` (exigida por `WLAN_CONNECTION_PARAMETERS`).
- **Alternativas consideradas:**
  - Painéis do Windows reposicionados: rejeitada pelo mantenedor; ancoram na barra nativa e alguns não aceitam mover.
  - Só abrir `ms-settings:sound` para trocar a saída: documentado, mas tira o usuário da Dock a cada troca; fica como recuo.
  - Popup sem ativação (`WS_EX_NOACTIVATE`, como a Ilha): não recebe Esc e só detecta clique fora com hook global de mouse, que o `CLAUDE.md` proíbe.
  - Wi-Fi ligado/desligado por `WlanSetInterface`: pode exigir elevação; `Windows.Devices.Radios` cobre Wi-Fi e Bluetooth sem admin.
- **Consequências:**
  - Abrir um painel tira o primeiro plano do app do usuário até fechar, como os painéis do Windows. A troca de idioma vai para a janela que estava em primeiro plano antes da abertura.
  - Custo parado zero: sem timer; os observadores (saídas, Wi-Fi) vivem só com o painel aberto.
  - Depois de uma troca de saída, o observador de volume é recriado para o novo padrão.
- **Riscos:**

| Risco | Impacto | Mitigação |
|---|---|---|
| CLSID, IID ou ordem dos métodos de `IPolicyConfig` mudar numa build do Windows | Troca falha, ou chamada no slot errado | Definição conferida em duas fontes independentes; teste de layout fixa o slot; falha de criação = Indisponível; falha de chamada = abre `ms-settings:sound` |
| Lista de Wi-Fi negada (acesso à localização desligado em builds recentes) | Sem redes no painel | Linha "Redes não listadas" que abre `ms-settings:privacy-location` |
| `SetForegroundWindow` recusado | Esc e clique fora não chegam | Painel segue por mouse; fecha no próximo clique na Dock ou na troca de app |
| App que ignora `WM_INPUTLANGCHANGEREQUEST` | Idioma não muda nele | Limite documentado do Windows; link para Configurações de idioma |

- **Validação:** teste de layout do slot `SetDefaultEndpoint`; enumeração real só leitura nesta máquina (17/dez/2026): 7 saídas com nomes e o padrão marcado, `IPolicyConfig` criado, 2 layouts com nomes distintos ("ABNT" e "ABNT2"), sem adaptador Wi-Fi, rádio Bluetooth presente; testes unitários do modelo, posição e recuo; PNGs dos painéis nos dois temas. NÃO PROVADO: a troca real de saída (não executada para não mexer no dispositivo do mantenedor), `WlanConnect`, ligar/desligar rádios, lista de Wi-Fi negada.
- **Revisitar quando:** a Microsoft documentar uma API para trocar a saída padrão, uma build quebrar `IPolicyConfig`, ou o painel precisar de mais de um adaptador Wi-Fi.

## ADR-022 — Acessibilidade da Dock: provedor UI Automation próprio e modo de foco por teclado

- **Status:** Aceita pelo mantenedor em 17/dez/2026 (escolha "Teclado + acessível" na lista de paridade com a Dock do macOS).
- **Data:** 17/dez/2026
- **Decisores:** mantenedor (aprova); agente a11y (Opus) redigiu
- **Requisitos afetados:** RNF-011 (acessibilidade), RF-036 (novo, PRD), RF-002, RF-011; ADR-016 (a Dock é uma janela layered desenhada na CPU)
- **PoCs relacionadas:** nenhuma
- **Contexto:**
  - Pelo ADR-016, a Dock é uma única janela layered (`WS_EX_LAYERED | WS_EX_NOACTIVATE`) desenhada com tiny-skia. Ela não tem controles do sistema, não responde a `WM_GETOBJECT` e não recebe teclado, então o Narrador não enxerga nada nela e não há como usá-la sem mouse.
  - O mantenedor aprovou "Teclado + acessível" (17/dez/2026): navegar pela Dock pelo teclado e leitores de tela lendo os ícones.
  - O RNF-011 e a seção 12 do DESIGN previam o AccessKit do Slint, mas o AccessKit do Slint cobre só as janelas do Slint (Control Center), não a janela layered da Dock.
  - O `windows` (windows-rs) já é dependência e a feature `Win32_UI_Accessibility` já está ligada. Ela traz `IRawElementProviderSimple`, `IRawElementProviderFragment`, `IRawElementProviderFragmentRoot`, `IInvokeProvider`, `UiaReturnRawElementProvider`, `UiaHostProviderFromHwnd` e os `UiaRaise*Event`, todos documentados.
  - O `cargo tree -i accesskit` (17/dez/2026) mostra que `accesskit 0.25` e `accesskit_windows 0.35` já entram no binário pelo Slint (`i-slint-backend-winit` → `accesskit_winit`).
- **Decisão:**
  1. **Provedor UIA próprio** em `platform/windows/uia/`, com as interfaces cruas do `windows`, sem crate nova. A raiz é um fragment root com papel `ToolBar`, nome "WinMcDock" e host `UiaHostProviderFromHwnd(hwnd)`. Cada item é um fragmento filho. Apps, Iniciar, Pesquisar, controles do sistema, Lixeira e "Mostrar área de trabalho" são `Button` com o padrão Invoke. O relógio é `ListItem`, sem Invoke. Divisórias ficam fora da árvore. O nome é o do app, ou o do controle com o valor ("Volume: 62%", "Relógio 10:31"). Os estados executando, fixado e em primeiro plano vão em `ItemStatus`. O retângulo vem em coordenadas de tela, do slot em repouso (o mesmo do hit-test). O `RuntimeId` é estável por item (hash do `AppId` ou do tipo), não pelo índice.
  2. O modelo puro (nomes, papéis, estados, ordem, foco do teclado e diferença entre árvores) mora em `core/a11y/` e é testado sem Windows. O provedor só lê um snapshot (`Mutex`) publicado pela thread de UI, porque o UIA chama o provedor nas threads dele (`ProviderOptions_ServerSideProvider` sem `UseComThreading`). `Invoke` e `SetFocus` só postam a ação para a thread de UI (`slint::invoke_from_event_loop`). Nada bloqueia a UI e nenhum `RefCell` da UI é tocado fora dela.
  3. **Eventos:** `UiaRaiseStructureChangedEvent(ChildrenInvalidated)` quando a lista de itens muda; mudança de `Name` quando só o valor muda (relógio, volume); `UIA_AutomationFocusChangedEventId` quando o foco do teclado anda. Todos só com `UiaClientsAreListening()`. A janela responde a `WM_GETOBJECT` só para `UiaRootObjectId` e só na Dock principal; as cópias de outros monitores (multi_dock) não são expostas nesta versão.
  4. **Atalho global** por `RegisterHotKey` (documentado; não é hook), padrão **Win+Shift+D**, configurável na página Geral ("Atalho para focar a Dock": desligado, Win+Shift+D, Ctrl+Alt+D, Ctrl+F3). Win+Alt+D foi descartado porque o Windows 11 já o usa para mostrar e ocultar data e hora (lista de atalhos da Microsoft, consultada em 17/dez/2026). Uma falha de registro (atalho já usado por outro app) é registrada no log e a Dock segue sem ele.
  5. **Modo de foco:** o atalho guarda a janela em primeiro plano, chama `SetForegroundWindow` na Dock (permitido: o processo acabou de receber a entrada) e registra, **só enquanto o modo dura**, as teclas ←, →, Home, End, Enter, Espaço, Esc, Shift+F10 e a tecla Menu como atalhos da própria janela. Assim todas chegam como `WM_HOTKEY`, sem hook e sem tratar `WM_KEYDOWN`. ←/→ movem o anel de foco, Home/End vão às pontas, Enter/Espaço ativam, Shift+F10/Menu abrem o menu de contexto, Esc sai e devolve o primeiro plano à janela anterior. Ativar um item, abrir o menu, clicar na Dock, outra janela ganhar o primeiro plano ou 30 s sem tecla encerram o modo e desfazem os registros temporários. Nesses casos o primeiro plano não é devolvido, para não brigar com o app aberto nem com o menu.
  6. **Anel de foco:** o que já existe no pintor (`keyboard_focus`, tokens `focus_ring_width`/`focus_ring_gap`, cor `focus_ring`). Quando o accent não chega a 3:1 sobre o material, o anel usa o contorno de contraste da pílula (`accent_outline`). Aparece só no modo de teclado e nunca por uso do mouse. Não tem transição, então a redução de movimento é respeitada por construção.
  7. **Alto contraste:** com `SPI_GETHIGHCONTRAST` ligado, os tokens da Dock trocam texto, glifos, anel de foco e cápsula por cores do sistema (`GetSysColor`: `COLOR_WINDOW`, `COLOR_WINDOWTEXT`, `COLOR_HIGHLIGHT`), opacas. O valor é relido a cada `WM_SETTINGCHANGE`.
- **Alternativas consideradas:**

| Alternativa | Vantagens | Desvantagens | Motivo da rejeição |
|---|---|---|---|
| Provedor UIA cru (`windows`) | Sem crate nova; controle total de papéis, nomes e eventos; segue a documentação da Microsoft | ~500 linhas de COM com `unsafe` em `platform/windows/` | (escolhida) |
| `accesskit_windows` direto | Já está no binário pelo Slint (custo extra perto de zero); árvore declarativa | Versão presa à do Slint (o `accesskit_windows` muda de API a cada minor e teria de casar com `i-slint-backend-winit`); é uma dependência direta nova, que pede ADR de qualquer forma; o adapter quer controlar o foco da janela, o que não combina com uma janela `NOACTIVATE` | Acoplamento de versão com o Slint e ganho pequeno numa árvore de um nível |
| `IAccessible` (MSAA) | API antiga e simples | Legada; o Narrador a vê pela ponte MSAA→UIA, com papéis e eventos mais pobres | UIA é a API atual |
| Hook de teclado (`WH_KEYBOARD_LL`) para a navegação | Pega qualquer tecla sem foco | Hook global, proibido pelo `CLAUDE.md` | Proibido |
| Tratar `WM_KEYDOWN` na janela da Dock | Caminho clássico | Exige foco real (`SetForegroundWindow` pode ser recusado) e um braço de perda de foco na janela de outro agente | `RegisterHotKey` temporário funciona mesmo sem o primeiro plano e mexe menos na janela |

- **Consequências:**
  - O Narrador e outros clientes UIA leem a Dock principal. O custo parado é zero: sem timer, o snapshot só é republicado quando itens, valores, foco ou posição mudam, e os eventos só saem com cliente ouvindo.
  - Durante o modo de foco, as setas, Enter, Espaço e Esc pertencem à Dock no sistema inteiro, mesmo que o `SetForegroundWindow` seja recusado. Saídas automáticas (troca de primeiro plano, inatividade de 30 s) limitam o efeito.
  - Feature nova do crate `windows`: nenhuma. `Win32_UI_Accessibility`, `Win32_UI_Input_KeyboardAndMouse` e `Win32_System_Com` já estavam ligadas.
- **Riscos:**

| Risco | Impacto | Mitigação |
|---|---|---|
| Atalho escolhido já registrado por outro app | O modo de foco não abre pelo teclado | Log de aviso; quatro opções na página Geral, mais "desligado" |
| `SetForegroundWindow` recusado | O leitor de tela não recebe o foco, mas as teclas funcionam | Modo segue por `WM_HOTKEY`; sai na troca de primeiro plano ou em 30 s |
| Teclas temporárias presas (o modo não saiu) | Setas e Enter "somem" nos outros apps | Saída por Esc, troca de primeiro plano, clique, ativação, inatividade, desligar o atalho e no encerramento |
| Chamadas UIA em threads do UIA | Corrida com a thread de UI | Snapshot imutável atrás de `Mutex`; ações só por mensagem à thread de UI |
| Cópias da Dock em outros monitores sem UIA | Leitor de tela não as lê | Limite desta versão; a principal tem os mesmos itens |

- **Validação:** ver a tabela; NÃO PROVADO é o que não foi executado nesta máquina.

| Prova | Tipo | Resultado |
|---|---|---|
| Árvore pura (nomes, papéis, estados, ordem, chaves) e modelo de foco | teste unitário (`core/a11y`, `shell/keyboard`) | passou (17/dez/2026) |
| Árvore UIA e Invoke numa instância isolada | cliente `UIAutomationClient` (PowerShell), 17/dez/2026 | Raiz ToolBar "WinMcDock" com 16 filhos na ordem da Dock, nomes ("Volume: 100%", "Relógio 15:01, 17/12/2026"), `ItemStatus` ("Aberto, em primeiro plano"), retângulos em tela e `FromPoint` corretos; Invoke em "Configurações da Dock" abriu o Control Center (log) |
| Modo de foco por `WM_HOTKEY` postado | mesmo cliente | `SetForegroundWindow` aceito; o elemento com foco do sistema (`FocusedElement`) foi o item da Dock e seguiu a seta →; Esc saiu do modo; a devolução do primeiro plano não foi medida (só a ausência do aviso "foreground not restored" no log) |
| Evento `AutomationFocusChanged` | mesmo cliente | NÃO PROVADO: o cliente gerenciado do .NET não recebeu o evento (limite suspeito do cliente, não confirmado) |
| Fala do Narrador | teste com leitor de tela | NÃO PROVADO |
| Registro do atalho padrão, atalho real (tecla física), Enter/Espaço/Home/Menu, âncora do menu após a revelação, retenção da ocultação automática, troca do atalho pelo Control Center, eventos de estrutura e de nome, alto contraste na tela | teste manual | NÃO PROVADO até o mantenedor testar; paleta de alto contraste coberta só por teste unitário |

- **Revisitar quando:** o Slint expuser um caminho de AccessKit para janelas que não são do Slint, as cópias multi-monitor precisarem de UIA, ou o mantenedor pedir um atalho gravável (qualquer combinação) no lugar da lista.
