# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 167 files · ~178,767 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 23 file(s) not represented in the graph (top: .slint 16, (none) 2, .ico 1)

## Summary
- 3291 nodes · 8218 edges · 165 communities (131 shown, 34 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 453 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bbb0bd15`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- dock.rs
- windows/mic.rs
- ADR-003 Slint como framework de UI e licenca
- CLAUDE.md - instrucoes completas para agentes
- Design System and Brand
- Architecture and Contracts
- Referencias visuais do mantenedor (assets, alta fidelidade, inspiracao)
- instance.rs
- Control Center Wireframes
- tray.rs
- recycle_bin.rs
- Popover Wireframes
- live.rs
- store.rs
- mapping.rs
- Brand Logos and Apple Dock
- Theme
- app_windows
- Distribution and CI
- High-Fidelity Dock
- logging.rs
- icons.rs
- application/island.rs
- Colorful Dock and Badges
- Muse Settings Refs
- events.rs
- Native Bar Coexistence
- Linux Adapter
- Reflective Dock
- Agent Orchestration
- System Tray Cluster
- Risks
- Accessibility
- Window Preview
- Monitors and Auto-hide
- Environment Pitfalls
- Minimal Dock Ref
- audio.rs
- Modular Monolith
- Observability
- Windows APIs
- Clock and Calendar
- App Launcher
- Test Matrix
- Toolchain
- winmcdock Crate
- Release Chain
- main.rs
- README.md
- magnify.rs
- normalize.rs
- window_manager.rs
- thumbnail.rs
- application/preview.rs
- media.rs
- dock_painter.rs
- shell/mod.rs
- PlatformResult
- drop_target.rs
- catalog.rs
- probe.rs
- presentation/control_center.rs
- Análise competitiva: Doca
- live.rs
- launch.rs
- .command
- view.rs
- appbar.rs
- taskbar.rs
- application/preview.rs
- text.rs
- SurfaceInput
- updater.rs
- Ctx
- ADR-015 Pipeline de icones (Native/Rounded/Glass), cache
- .card_content
- doc/README.md (indice da documentacao)
- run
- Config
- super
- update.rs
- Modulo platform (PAL, traits e Capabilities)
- window_info
- HWND
- last_os_error
- island_painter.rs
- ADR-008 Material de vidro via DWM documentado + fallback
- PoC-03 Click-through da area transparente
- DESIGN.md secoes 2.1-2.3 e 13-15 adicionadas (referencias, marca pixel art, paleta, Control Center)
- Command
- Referencias de alta fidelidade (conceitos de Dock)
- ADR-003 Slint como UI (Proposta, depende de PoC e licenca)
- tile.rs
- display.rs
- ADR-004 Camada platform/ com Capabilities
- RgbaImage
- UpdateOffer
- UpdateError
- Marco 0.1.0 (Windows x64, Fases 1 a 3)
- MenuAction
- DockState
- PlatformError
- preview_painter.rs
- render_test.rs
- cache.rs
- windows/primary_bar.rs
- GUID
- .open
- desktop.rs
- shell_keys.rs
- dock_painter/tests.rs
- Island
- .kick
- TrayAction
- diff
- Version
- core/media.rs
- wndproc
- Capabilities
- AppId
- dev-live.ps1
- PreviewWindow
- UpdateView
- PreviewHit
- PointerButton
- process_stats.rs
- autostart.rs
- icons/mod.rs
- RotatingFile
- HoverAction
- taskbar_pins.rs
- pathbuf
- Ev
- duration
- pages/animations.rs
- application/primary_bar.rs
- MonitorInfo
- items.rs
- DropInput
- AppId
- Rgba
- PinnedApp
- OpenTarget
- config/mod.rs
- 9. Widgets e ícones
- PrimaryBar
- LevelBars
- AppLauncher
- notice.rs
- TrayAction
- MeterWorker
- RF-005 Gerenciamento de janelas
- schema/control_center.rs
- MediaSnapshot
- TrayMenuState
- Ctx<'_>
- DockItem
- PreviewPainter
- background
- Watch

## God Nodes (most connected - your core abstractions)
1. `PlatformResult` - 163 edges
2. `Config` - 85 edges
3. `AppId` - 78 edges
4. `RgbaImage` - 77 edges
5. `Rgba` - 58 edges
6. `App` - 53 edges
7. `WindowId` - 53 edges
8. `PinnedApp` - 51 edges
9. `PhysicalRect` - 43 edges
10. `DockState` - 42 edges

## Surprising Connections (you probably didn't know these)
- `Regra: Dock e um unico container com apps e controles, sem icones placeholder` --semantically_similar_to--> `Dock unificada: apps, indicadores, controles, relogio no mesmo container`  [INFERRED] [semantically similar]
  assets/references/README.md → doc/BRIEFING.md
- `Handles e FFI: RAII, unsafe so em platform/windows, SAFETY` --semantically_similar_to--> `Politica de unsafe e FFI (SAFETY, RAII)`  [INFERRED] [semantically similar]
  SECURITY.md → doc/ARCHITECTURE.md
- `Proposta de valor: fidelidade visual, nativo e leve, integracao real, privacidade, honestidade tecnica` --semantically_similar_to--> `Identidade visual propria inspirada na Dock da Apple`  [INFERRED] [semantically similar]
  PROJECT_CONTEXT.md → doc/BRIEFING.md
- `Restricoes tecnicas (nativo, sem admin, sem injecao, APIs documentadas)` --semantically_similar_to--> `Stack proibida (Electron, Tauri/WebView2, React, Node, backend local, banco)`  [INFERRED] [semantically similar]
  doc/BRIEFING.md → CLAUDE.md
- `Config` --references--> `Updates`  [INFERRED]
  desktop/src/config/schema/mod.rs → desktop/src/config/schema/updates.rs

## Import Cycles
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/core/command.rs -> desktop/src/core/dock.rs -> desktop/src/core/command.rs`
- 2-file cycle: `desktop/src/core/dock.rs -> desktop/src/core/mod.rs -> desktop/src/core/dock.rs`
- 2-file cycle: `desktop/src/application/mod.rs -> desktop/src/application/paths.rs -> desktop/src/application/mod.rs`
- 2-file cycle: `desktop/src/application/shell/drag.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag.rs`
- 2-file cycle: `desktop/src/application/shell/icons.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons.rs`
- 2-file cycle: `desktop/src/config/schema/appearance.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/appearance.rs`
- 2-file cycle: `desktop/src/config/schema/mod.rs -> desktop/src/config/schema/monitors.rs -> desktop/src/config/schema/mod.rs`
- 2-file cycle: `desktop/src/core/image.rs -> desktop/src/core/mod.rs -> desktop/src/core/image.rs`
- 2-file cycle: `desktop/src/presentation/control_center.rs -> desktop/src/presentation/control_center/update_view.rs -> desktop/src/presentation/control_center.rs`
- 2-file cycle: `desktop/src/presentation/control_center.rs -> desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/config/schema/indicators.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/indicators.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/general.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/icons.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/windows.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/animations.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/appearance.rs -> desktop/src/presentation/control_center/mapping.rs`

## Hyperedges (group relationships)
- **Auxiliary popover wireframes sharing one card pattern** — assets_references_popovers_app_context, assets_references_popovers_volume, assets_references_popovers_calendar, assets_references_popovers_media_player, assets_references_popovers_window_preview [EXTRACTED 0.95]
- **Artefatos do processo de feature (spec, milestone, handoff, ADR, benchmark)** — doc_templates_feature_template_spec_feature, doc_templates_feature_template_milestone, doc_templates_template_handoff, doc_templates_template_adr, doc_templates_template_benchmark_report [EXTRACTED 0.95]
- **Control Center 11-section wireframe set** — assets_references_control_center_01_general, assets_references_control_center_02_appearance, assets_references_control_center_03_layout, assets_references_control_center_04_icons, assets_references_control_center_05_animations, assets_references_control_center_06_windows, assets_references_control_center_07_media, assets_references_control_center_08_system, assets_references_control_center_09_monitors, assets_references_control_center_10_performance, assets_references_control_center_11_about [EXTRACTED 1.00]
- **Referencias de inspiracao externas (Apple, Astryx, Linear, Muse, Raycast)** — assets_references_inspiration_apple_readme, assets_references_inspiration_astryx_readme, assets_references_inspiration_linear_readme, assets_references_inspiration_muse_readme, assets_references_inspiration_raycast_readme [EXTRACTED 1.00]
- **Modulos animation, config, icons e platform dependem so de core** — doc_architecture_modulo_animation, doc_architecture_modulo_config, doc_architecture_modulo_icons, doc_architecture_modulo_platform_pal, doc_architecture_modulo_core [EXTRACTED 1.00]
- **PoCs bloqueantes do Slint (01..04)** — doc_platform_integration_poc_01, doc_platform_integration_poc_02, doc_platform_integration_poc_03, doc_platform_integration_poc_04 [EXTRACTED 1.00]
- **Referencias externas de direcao visual (Apple, Astryx, Muse, Linear, Raycast)** — doc_design_ref_apple_hig, doc_design_ref_astryx, doc_design_ref_muse, doc_design_ref_linear, doc_design_ref_raycast [EXTRACTED 1.00]
- **WinMcDock logo and icon variants** — assets_references_identidade_logotipo_pixel_winmcdock_2, assets_references_identidade_logotipo_pixel_winmcdock_3, assets_references_identidade_icone_pixelado_de_janela_azul_brilhante_1 [EXTRACTED 1.00]
- **ADRs de plataforma e threads (004, 009, 012)** — doc_decisions_adr_004, doc_decisions_adr_009, doc_decisions_adr_012 [INFERRED 0.75]
- **Documentos de instrucao para agentes (AGENTS, CLAUDE, SECURITY)** — agents, claude, security [INFERRED 0.85]
- **Dock high-fidelity glass variants** — assets_references_high_fidelity_dock_frosted_glass, assets_references_high_fidelity_dock_glass_colorful, assets_references_high_fidelity_dock_glass_minimal, assets_references_high_fidelity_dock_glass_reflective [INFERRED 0.85]
- **Quatro diagramas da spec** — doc_templates_feature_template_spec_feature_quatro_diagramas, doc_templates_feature_readme_definition_of_ready, doc_templates_feature_template_spec_feature [INFERRED 0.85]

## Communities (165 total, 34 thin omitted)

### Community 0 - "dock.rs"
Cohesion: 0.17
Nodes (31): app(), app_names(), App, SystemControl, duplicate_pins_are_dropped(), exe_pin(), foreground_is_exclusive(), groups() (+23 more)

### Community 1 - "windows/mic.rs"
Cohesion: 0.07
Nodes (28): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), MicActivity, MicApp, name_prefers_session_then_stem(), active_app() (+20 more)

### Community 2 - "ADR-003 Slint como framework de UI e licenca"
Cohesion: 0.18
Nodes (15): ADR-003 Slint como framework de UI e licenca, ADR-007 Arquitetura orientada a eventos, render sob demanda, ADR-010 Escolha do renderizador do Slint, ADR-012 Modelo de threads (UI, plataforma, workers), Animacoes por tempo e reducao de movimento, PoC-01 Janela sem borda, topmost, sem foco, HWND, PoC-02 Custo de memoria/CPU/GPU dos renderizadores, Backlog priorizado da Fase 1 (+7 more)

### Community 3 - "CLAUDE.md - instrucoes completas para agentes"
Cohesion: 0.27
Nodes (11): AGENTS.md - ponto de entrada para agentes, CLAUDE.md - instrucoes completas para agentes, Politica de documentacao: uma casa por fato, ARCHITECTURE.md - monolito modular planejado, BRIEFING.md - briefing do produto, CHANGELOG.md - historico (Nao publicado), Reescrita da documentacao herdada de outro projeto, PROJECT_CONTEXT.md - o porque do projeto (+3 more)

### Community 4 - "Design System and Brand"
Cohesion: 0.14
Nodes (20): DECISIONS.md (registro de ADRs), PRD.md (requisitos do produto), Personas do produto, QUALITY.md (testes e benchmark), Como nasce uma feature (processo), Fluxo Opus especifica, Sonnet implementa, Opus revisa, Marcador [PRECISA ESCLARECER], TEMPLATE-milestone (doc-pai de fase) (+12 more)

### Community 5 - "Architecture and Contracts"
Cohesion: 0.17
Nodes (13): Contratos Command, PlatformEvent, DockState, Modelo de threads: UI, plataforma, workers (ADR-012), Modulo animation (magnificacao pura, tempo entra geometria sai), Modulo application (composicao e escolha do adapter), Modulo config (schema versionado, gravacao atomica), Modulo core (dominio puro, sem dependencias), Modulo icons (normalizacao e cache LRU), Modulo presentation (ponte core-Slint) (+5 more)

### Community 6 - "Referencias visuais do mantenedor (assets, alta fidelidade, inspiracao)"
Cohesion: 0.13
Nodes (16): ADR-001 App nativa Rust, sem web runtime, Control Center e componentes (metodo Astryx), Pendencia: raio da Dock capsula vs 20-24 DIP, Apple Human Interface Guidelines (referencia), Meta Astryx (referencia de tokens e componentes), Linear (referencia de hierarquia), Muse (referencia de Control Center), Raycast (referencia de experiencia desktop) (+8 more)

### Community 7 - "instance.rs"
Cohesion: 0.13
Nodes (8): ACTIVATE_MESSAGE, WINDOW_CLASS, acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 8 - "Control Center Wireframes"
Cohesion: 0.28
Nodes (19): Control Center: Geral (startup, auto-hide, language, reset), Control Center sidebar navigation (11 sections + search), Dock live preview panel (pill dock, app tiles, MIC POR NET VOL, clock), Disclaimer: illustrative values, capabilities depend on platform, no real integration, Settings row component (category label, title, toggle/slider/dropdown/chevron), Control Center: Aparencia (theme, Modern Glass, opacity 65%, blur 24 DIP), Modern Glass material with opacity/blur/accent controls, Control Center: Layout (icon size 32, height 54, radius 16, spacing 6, position, margin 8 DIP) (+11 more)

### Community 9 - "tray.rs"
Cohesion: 0.04
Nodes (14): ICON_RESOURCE_ID, ICON_UID, MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER, MENU_HIDE_DOCK, MENU_OPEN_SETTINGS (+6 more)

### Community 10 - "recycle_bin.rs"
Cohesion: 0.08
Nodes (7): empty(), icon(), is_full(), open(), reads_state_and_icons(), recycle(), os_error()

### Community 11 - "Popover Wireframes"
Cohesion: 0.18
Nodes (13): Wireframe: App context menu popover (Abrir, Nova janela, Fixar/desafixar, Fechar janela), Wireframe: App search popover (Pesquisa de aplicativos), Auxiliary popover pattern: dark rounded card, title, stacked row items, anchored above the dock, Wireframe: Calendar popover (Dezembro 2026, date settings), Floating dock bar: app icons with running dots plus tray (MIC, POR, NET, VOL, clock 20:30), Wireframe: Dynamic Island popover (contextual info, playback/volume, future temporary expansion), Wireframe: Hidden icons popover (platform items, settings access, fallback), Wireframe: Media player popover (album art, track, prev/pause/next) (+5 more)

### Community 12 - "live.rs"
Cohesion: 0.14
Nodes (15): Language, En, PtBr, System, ALL_MONITORS, cores(), cpu_is_share_of_all_cores(), cpu_percent() (+7 more)

### Community 13 - "store.rs"
Cohesion: 0.13
Nodes (29): ConfigError, Io, Serialize, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults(), future_version_loads_known_fields_and_is_preserved_on_save() (+21 more)

### Community 14 - "mapping.rs"
Cohesion: 0.12
Nodes (21): Appearance, CornerRadiusMode, Capsule, Fixed, Theme, Dark, Light, System (+13 more)

### Community 15 - "Brand Logos and Apple Dock"
Cohesion: 0.20
Nodes (10): Pixel icon: bright blue window orbs on dock, Logo Pixel WinMcDock 2 (dark, glowing blue), Logo Pixel WinMcDock 3 (light, horizontal wordmark), Apple classic macOS Dock reference, Apple modern Dock annotated reference (pt-BR), Dock sections: Finder, launchpad, apps, recents, files/trash divider, Floating rounded translucent dock bar with app icons and running-indicator dots, Dark variant with neon blue glow (+2 more)

### Community 16 - "Theme"
Cohesion: 0.13
Nodes (15): Preset, ClassicFrosted, Minimal, ModernGlass, Solid, PRESETS, PRESETS, c() (+7 more)

### Community 17 - "app_windows"
Cohesion: 0.18
Nodes (8): app_windows(), ComApartment, existing(), integration_own_window_lifecycle(), proc(), show_async(), wait_until(), WindowsPlatform

### Community 18 - "Distribution and CI"
Cohesion: 0.33
Nodes (6): ADR-011 Distribuicao via GitHub Releases, ADR-014 CI/CD com GitHub Actions, RF-024 Distribuicao via GitHub Releases, RNF-019 Portabilidade de codigo (CI Windows+Linux), Quality gates (fmt, clippy, test, build), Politica de dependencias e licencas

### Community 19 - "High-Fidelity Dock"
Cohesion: 0.40
Nodes (5): Dock ref 01: pill glass bar on black with colored reflections, High-fidelity: floating dock over desktop wallpaper above native taskbar, High-fidelity: frosted glass dock variant, High-fidelity: minimal glass dock variant, Floating glass pill dock bar (rounded capsule, translucent, rim light)

### Community 20 - "logging.rs"
Cohesion: 0.10
Nodes (17): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), rotates_by_size_and_keeps_three(), DiagnosticsError (+9 more)

### Community 21 - "icons.rs"
Cohesion: 0.05
Nodes (28): IconSource, alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract() (+20 more)

### Community 22 - "application/island.rs"
Cohesion: 0.11
Nodes (16): ANIM_FRAME, DWELL, EQ_FRAME, LEAVE_DELAY, load_fonts(), MORPH, notice(), NOTICE_POLL (+8 more)

### Community 23 - "Colorful Dock and Badges"
Cohesion: 0.50
Nodes (4): Dock ref 03: bar with rounded-square icon tiles and rim light, High-fidelity: colorful glass dock variant (icon tiles), Notification badge on app icon (9+, 3), Running-app indicator dots under icons

### Community 24 - "Muse Settings Refs"
Cohesion: 0.50
Nodes (4): Muse settings window, dark theme, Muse settings window, light theme, Same settings surface in dark and light themes with blue accent, Settings layout: icon sidebar with selected pill, rounded card sections in content pane

### Community 25 - "events.rs"
Cohesion: 0.06
Nodes (28): diff_tracks_create_change_destroy(), drain_commands(), emit_action(), emit_snapshot(), exclude_pid(), group_running(), group_running_keeps_first_seen_order(), HOOK_RANGES (+20 more)

### Community 26 - "Native Bar Coexistence"
Cohesion: 0.50
Nodes (4): Coexistencia com a barra nativa (ADR-009), Modulo diagnostics (tracing, panic hook, log local), Privacidade dos logs (sem titulos de janela em info, sem envio remoto), Recuperacao: restaurar barra nativa em saida, panic e TaskbarCreated

### Community 27 - "Linux Adapter"
Cohesion: 0.50
Nodes (4): ADR-013 Adapter Linux: X11 e Wayland distintos, Tecnologias Linux candidatas (EWMH, layer-shell, D-Bus), PoC-15..18 Linux (X11, KDE, GNOME, servicos), RF-023 Suporte a Linux

### Community 28 - "Reflective Dock"
Cohesion: 1.00
Nodes (3): Dock ref 05: vivid glass bar with strong reflection and neon rim, Colored floor reflection of icons beneath the dock, High-fidelity: reflective glass dock variant with floor reflection

### Community 38 - "audio.rs"
Cohesion: 0.07
Nodes (15): PlatformResult, SystemAudio, WindowManager, clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter (+7 more)

### Community 50 - "magnify.rs"
Cohesion: 0.09
Nodes (40): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+32 more)

### Community 51 - "normalize.rs"
Cohesion: 0.14
Nodes (34): add_hairline(), alpha(), bbox(), bench_normalize_256_to_64(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles(), IconStyle (+26 more)

### Community 53 - "window_manager.rs"
Cohesion: 0.05
Nodes (11): app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), is_app_window() (+3 more)

### Community 54 - "thumbnail.rs"
Cohesion: 0.05
Nodes (12): APP_ICON_ID, CLASS, CLASS_NAME, DEFAULT_DPI, MK_BUTTONS, register_class(), WM_FLUSH_INPUT, CLASS (+4 more)

### Community 55 - "application/preview.rs"
Cohesion: 0.27
Nodes (8): background(), dismiss(), hover(), post(), Preview, Target, with_preview(), with_preview_now()

### Community 56 - "media.rs"
Cohesion: 0.10
Nodes (26): bind(), Bound, command(), cpu_time(), current_cover(), current_media(), current_session(), current_thumbnail() (+18 more)

### Community 57 - "dock_painter.rs"
Cohesion: 0.08
Nodes (26): Mirror, MirrorAction, Activate, Menu, Volume, MultiDock, AudioState, DockPainter (+18 more)

### Community 58 - "shell/mod.rs"
Cohesion: 0.09
Nodes (29): Boot, compose(), ANIM_BOUNCE, ANIM_DRAG, ANIM_HUD, ANIM_MAGNIFY, App, FRAME_INTERVAL (+21 more)

### Community 59 - "PlatformResult"
Cohesion: 0.11
Nodes (18): access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch, notification_access(), NotificationAccess (+10 more)

### Community 60 - "drop_target.rs"
Cohesion: 0.07
Nodes (9): all_files(), APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), DropTarget_Impl, file_paths(), pinnable(), rejects_documents_folders_and_empty() (+1 more)

### Community 61 - "catalog.rs"
Cohesion: 0.11
Nodes (15): default_pins(), default_pins_pick_by_identity_in_order(), entry(), CatalogEntry, build_entries(), classifies_and_dedups(), display_name(), entry() (+7 more)

### Community 62 - "probe.rs"
Cohesion: 0.09
Nodes (13): Degraded, capabilities(), window_icon_resource(), ensure_com(), BACKDROP_MIN_BUILD, network_list_responds(), NO_BATTERY, parse_build() (+5 more)

### Community 63 - "presentation/control_center.rs"
Cohesion: 0.18
Nodes (8): ControlCenterHooks, fold(), matches_query(), PREVIEW_FALLBACK_SIZE, PreviewRequestHook, search_ignores_case_and_accents(), Shared, SYSTEM_TRANSLATION

### Community 64 - "Análise competitiva: Doca"
Cohesion: 0.12
Nodes (16): 10.1 Anatomia e estados da Ilha, 10.2 Fontes de dados no WinMcDock e classificação, 10.3 Custo medido do Doca, 10.4 Proposta: HUD de volume do WinMcDock (0.1.0 se couber), 10.5 A Ilha para o WinMcDock: notas de backlog, 10.6 Não observado, 10. Ilha, mídia e volume, 1. O que o Doca é (+8 more)

### Community 65 - "live.rs"
Cohesion: 0.16
Nodes (14): monitor_target_roundtrips_and_falls_back(), MonitorTarget, All, Monitor, Primary, connect(), LivePages, monitor_choice() (+6 more)

### Community 66 - "launch.rs"
Cohesion: 0.09
Nodes (25): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), ALL, BOUNCE_PAUSE, curves_stay_subtle_and_in_range() (+17 more)

### Community 67 - ".command"
Cohesion: 0.11
Nodes (11): App, App, App, App, background(), log_err(), post(), quit_loop() (+3 more)

### Community 68 - "view.rs"
Cohesion: 0.09
Nodes (39): app_item(), app_of(), bgra_premul_to_rgba(), blank_icons_are_detected(), context_menu_model(), drag_dock(), every_pin_drags_to_every_slot_both_ways(), EXPLORER_AUMID (+31 more)

### Community 69 - "appbar.rs"
Cohesion: 0.08
Nodes (15): PhysicalRect, AppBar, appbar_data(), AppBarNotice, FullScreen, Moved, None, MAX_BARS (+7 more)

### Community 70 - "taskbar.rs"
Cohesion: 0.11
Nodes (34): Active, ACTIVE, appbar_data(), appbar_state(), apply(), child_hide_and_wait(), format_state(), hide_native_taskbar() (+26 more)

### Community 71 - "application/preview.rs"
Cohesion: 0.18
Nodes (9): FADE_FRAME, Shown, thumb_rects(), FADE, MAX_CARDS, place(), place_centres_above_the_dock_and_clamps_to_the_work_area(), PreviewCard (+1 more)

### Community 72 - "text.rs"
Cohesion: 0.16
Nodes (9): CACHE_LIMIT, FontKind, Symbols, Text, Fonts, Glyph, size_key(), ellipsize() (+1 more)

### Community 73 - "SurfaceInput"
Cohesion: 0.08
Nodes (26): SurfaceInput, DpiChanged, Leave, Move, Press, Release, Wheel, bounds_must_match_frame() (+18 more)

### Community 74 - "updater.rs"
Cohesion: 0.06
Nodes (25): CHUNK, cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), CONNECT_TIMEOUT_MS, HashObject, hex(), install_and_relaunch(), old_path() (+17 more)

### Community 75 - "Ctx"
Cohesion: 0.11
Nodes (18): Ctx, Slot, color(), Symbol, Battery, Language, Microphone, Muted (+10 more)

### Community 76 - "ADR-015 Pipeline de icones (Native/Rounded/Glass), cache"
Cohesion: 0.14
Nodes (16): ADR-005 Persistencia JSON versionado, gravacao atomica, ADR-015 Pipeline de icones (Native/Rounded/Glass), cache, Estilos de icone Native, Rounded, Glass, PoC-05 Icones em alta resolucao (Shell), PoC-06 Identidade de app e agrupamento, RF-003 Icones reais dos aplicativos, RF-004 Gerenciamento de aplicativos, RF-008 Menu de contexto (+8 more)

### Community 77 - ".card_content"
Cohesion: 0.24
Nodes (7): draw_symbol(), rrect(), solid(), Ctx, fade(), Layout, Rect

### Community 78 - "doc/README.md (indice da documentacao)"
Cohesion: 0.15
Nodes (12): DESIGN.md (design system), Identidade da marca pixel art (simbolo da Dock), Paleta e tokens semanticos (Brand Blue 0088F5), Temas Dark Glass, Light, System, Adaptive Glass, Tokens de design em DIP (preliminares), Matriz de compatibilidade Windows/X11/Wayland, Regressao visual com baseline aprovada, doc/README.md (indice da documentacao) (+4 more)

### Community 79 - "run"
Cohesion: 0.14
Nodes (14): ActionSink, Context, create_window(), install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread (+6 more)

### Community 80 - "Config"
Cohesion: 0.05
Nodes (22): Settings, reduced_motion(), Config, sanitize_clamps_and_reports(), idx(), pick(), UiState, AboutPage (+14 more)

### Community 81 - "super"
Cohesion: 0.07
Nodes (17): rgba_roundtrip_and_validation(), Behavior, Icons, IconStyle, Native, Rounded, Island, Layout (+9 more)

### Community 82 - "update.rs"
Cohesion: 0.09
Nodes (36): ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix(), EXE_ASSET (+28 more)

### Community 83 - "Modulo platform (PAL, traits e Capabilities)"
Cohesion: 0.17
Nodes (10): Convencoes de codigo Rust (rustfmt, clippy, sem unwrap, SAFETY), Quality gates planejados (fmt, clippy, test, build --locked, cargo deny), Adapter platform/linux (Fase 7), Adapter platform/windows (unsafe e FFI isolados), Capabilities: Suportado, Degradado, Indisponivel, Modulo platform (PAL, traits e Capabilities), Dock unificada: apps, indicadores, controles, relogio no mesmo container, Problema: limitacoes da barra de tarefas do Windows (+2 more)

### Community 84 - "window_info"
Cohesion: 0.30
Nodes (11): emit(), reconcile(), win_event_proc(), hwnd_of(), process_image_path(), traits_of(), window_aumid(), window_id() (+3 more)

### Community 85 - "HWND"
Cohesion: 0.22
Nodes (8): Shared, translate(), wndproc(), delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), remove_tray_icon_on_crash(), Tray

### Community 86 - "last_os_error"
Cohesion: 0.11
Nodes (9): Surface, IslandWindow, manual_level_bars_cost(), pump(), Shared, Surface, translate(), wndproc() (+1 more)

### Community 87 - "island_painter.rs"
Cohesion: 0.05
Nodes (34): app_label(), BUTTONS, c(), Content, format_time(), frame_size(), hit_test(), IslandButton (+26 more)

### Community 88 - "ADR-008 Material de vidro via DWM documentado + fallback"
Cohesion: 0.23
Nodes (12): ADR-008 Material de vidro via DWM documentado + fallback, ADR-009 Coexistencia com a barra nativa, Material de vidro e fallback translucido, DWMWA_SYSTEMBACKDROP_TYPE (Windows 11 build 22621), APIs proibidas como caminho principal, PoC-04 Blur real com janela transparente do Slint, PoC-12 Ocultar barra nativa de forma reversivel, RF-016 Gerenciamento da barra original do Windows (+4 more)

### Community 89 - "PoC-03 Click-through da area transparente"
Cohesion: 0.29
Nodes (10): Dynamic Magnification (modelo), Barra unica flutuante (anatomia da Dock), PoC-03 Click-through da area transparente, PoC-08 Abrir Menu Iniciar e Pesquisa, RF-001 Dock flutuante, RF-002 Interface unificada, RF-006 Dynamic Magnification, Mod MacOS Style Dock (GPL-3.0) (+2 more)

### Community 90 - "DESIGN.md secoes 2.1-2.3 e 13-15 adicionadas (referencias, marca pixel art, paleta, Control Center)"
Cohesion: 0.25
Nodes (8): Inspiracao Apple (HIG): geometria, material e movimento da Dock, Inspiracao Linear: hierarquia e densidade visual, Inspiracao Muse: painel de configuracoes, Inspiracao Raycast: pesquisa e configuracoes desktop, Wireframes Control Center (onze telas), Identidade visual propria inspirada na Dock da Apple, DESIGN.md secoes 2.1-2.3 e 13-15 adicionadas (referencias, marca pixel art, paleta, Control Center), Proposta de valor: fidelidade visual, nativo e leve, integracao real, privacidade, honestidade tecnica

### Community 91 - "Command"
Cohesion: 0.09
Nodes (23): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+15 more)

### Community 92 - "Referencias de alta fidelidade (conceitos de Dock)"
Cohesion: 0.29
Nodes (8): high-fidelity/components - reservado, high-fidelity/dark - reservado, high-fidelity/interactions - reservado, high-fidelity/light - reservado, Referencias de alta fidelidade (conceitos de Dock), Referencias visuais: wireframes de baixa fidelidade (26), Wireframes popovers (inclui funcoes futuras), Wireframe system-tray (menu rapido)

### Community 93 - "ADR-003 Slint como UI (Proposta, depende de PoC e licenca)"
Cohesion: 0.25
Nodes (6): Inspiracao Astryx: componentes, tokens semanticos, estados, acessibilidade, ADR-003 Slint como UI (Proposta, depende de PoC e licenca), ADR-001..ADR-015 decisoes-chave, Modulo ui (.slint, design system e tokens), PoC descartada Rust + Slint 1.19.1 (so indicio de viabilidade), Hipoteses a validar H1-H6

### Community 94 - "tile.rs"
Cohesion: 0.14
Nodes (24): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+16 more)

### Community 95 - "display.rs"
Cohesion: 0.13
Nodes (15): collect_monitor(), DEFAULT_DPI, from_wide(), handles(), id_is_stable_and_ignores_padding(), monitor_id(), monitor_info(), monitor_info_ex() (+7 more)

### Community 96 - "ADR-004 Camada platform/ com Capabilities"
Cohesion: 0.50
Nodes (5): ADR-004 Camada platform/ com Capabilities, Capabilities e fallbacks (Suportado/Degradado/Indisponivel), RF-022 Capacidades de plataforma e fallback, STACK.md (stack e licencas), Tecnologias aprovadas (Rust, serde, tracing, windows-rs)

### Community 97 - "RgbaImage"
Cohesion: 0.12
Nodes (9): RgbaImage, decode(), encode(), Entry, IconCache, IconKey, Reader, Reader<'a> (+1 more)

### Community 98 - "UpdateOffer"
Cohesion: 0.36
Nodes (4): App, check(), install(), UpdateOffer

### Community 99 - "UpdateError"
Cohesion: 0.10
Nodes (25): parse_release(), release_json_parses_with_unknown_fields(), UpdateError, BadReleaseJson, ChecksumMismatch, HttpStatus, Io, NotFound (+17 more)

### Community 100 - "Marco 0.1.0 (Windows x64, Fases 1 a 3)"
Cohesion: 0.67
Nodes (3): Marco 0.1.0 (Windows x64, Fases 1 a 3), Roadmap de fases 0 a 7, Recomendacoes para a v0.1.0

### Community 101 - "MenuAction"
Cohesion: 0.21
Nodes (14): AppMenuFacts, context_menu(), MenuAction, Close, DockOptions, EmptyRecycleBin, Launch, Minimize (+6 more)

### Community 103 - "PlatformError"
Cohesion: 0.16
Nodes (7): join_args(), launch_error(), launch_errors_are_typed(), quote_arg(), quoting_follows_commandlinetoargvw_rules(), shell_execute(), shell_open()

### Community 104 - "preview_painter.rs"
Cohesion: 0.17
Nodes (20): CardRects, cross(), draw_icon(), DWELL, fill_rrect(), fit(), fit_keeps_aspect_and_never_upscales(), GRACE (+12 more)

### Community 105 - "render_test.rs"
Cohesion: 0.14
Nodes (9): PAGE_IDS, connect(), Headless, render_pages_headless(), crc32(), memory_mb(), open_switch_theme_close_and_measure(), snapshot() (+1 more)

### Community 106 - "cache.rs"
Cohesion: 0.20
Nodes (16): disk_roundtrip_and_stamp_invalidation(), EXT, get(), hash_is_stable_and_key_sensitive(), img(), key(), lru_evicts_by_byte_limit(), MAGIC (+8 more)

### Community 107 - "windows/primary_bar.rs"
Cohesion: 0.07
Nodes (11): PlatformError, Denied, Io, NotFound, Os, Unavailable, SETTLE_TIMER, SETTLE_TIMER_MS (+3 more)

### Community 109 - ".open"
Cohesion: 0.18
Nodes (6): apply_language(), ControlCenter, ControlCenterError, Create, Show, remember_system_translation()

### Community 111 - "shell_keys.rs"
Cohesion: 0.11
Nodes (10): chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), decoded(), open(), ShellSurface, Search, Start (+2 more)

### Community 112 - "dock_painter/tests.rs"
Cohesion: 0.22
Nodes (21): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon() (+13 more)

### Community 114 - ".kick"
Cohesion: 0.09
Nodes (9): App, App, App, App, App, App, pin_for_running(), running_pins_keep_identity_and_pick_a_launchable_target() (+1 more)

### Community 115 - "TrayAction"
Cohesion: 0.15
Nodes (11): Item, About, Autostart, CheckUpdates, Header, OpenSettings, Quit, ToggleDock (+3 more)

### Community 116 - "diff"
Cohesion: 0.53
Nodes (6): Change, Changed, Created, Destroyed, None, diff()

### Community 117 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 118 - "core/media.rs"
Cohesion: 0.53
Nodes (4): debug_hides_text(), position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 119 - "wndproc"
Cohesion: 0.18
Nodes (11): callback_message(), create_window(), Extra, Host, PrimaryBarEvent, Extras, Failed, Reserved (+3 more)

### Community 120 - "Capabilities"
Cohesion: 0.24
Nodes (7): Capabilities, CapabilityLevel, Supported, Unavailable, battery_flags(), battery_from_flag(), battery_level()

### Community 121 - "AppId"
Cohesion: 0.12
Nodes (19): App, file_stamp(), IconJob, spawn_icon_worker(), click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus (+11 more)

### Community 122 - "dev-live.ps1"
Cohesion: 0.60
Nodes (3): Invoke-Build(), Restart-Dock(), Write-Step()

### Community 123 - "PreviewWindow"
Cohesion: 0.09
Nodes (10): BgraFrame, cpu_time(), frame(), live_thumbnail_in_layered_popup(), PreviewWindow, pump_for(), register_class(), Surface (+2 more)

### Community 124 - "UpdateView"
Cohesion: 0.09
Nodes (17): check_results_map_to_page_states(), offer(), UpdateFailure, BadRelease, Network, NotWritable, Other, RateLimited (+9 more)

### Community 125 - "PreviewHit"
Cohesion: 0.33
Nodes (9): cards_sit_side_by_side_inside_the_panel(), hit_test(), hit_test_prefers_close_over_card(), layout(), media_row_adds_three_buttons_below_the_cards(), PreviewHit, Card, Close (+1 more)

### Community 126 - "PointerButton"
Cohesion: 0.50
Nodes (4): PointerButton, Left, Middle, Right

### Community 127 - "process_stats.rs"
Cohesion: 0.13
Nodes (6): current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 128 - "autostart.rs"
Cohesion: 0.14
Nodes (8): builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME, WindowsPlatform

### Community 129 - "icons/mod.rs"
Cohesion: 0.18
Nodes (15): DEFAULT_MEMORY_LIMIT_BYTES, blit_over(), filled_tile(), fit(), native(), place_centered(), axis_weights(), PremulImage (+7 more)

### Community 131 - "HoverAction"
Cohesion: 0.13
Nodes (17): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+9 more)

### Community 132 - "taskbar_pins.rs"
Cohesion: 0.26
Nodes (18): LaunchTarget, AppUserModelId, Executable, Shortcut, is_file_path(), display_name(), exe_target(), exe_target_for() (+10 more)

### Community 133 - "pathbuf"
Cohesion: 0.22
Nodes (13): AFTER_UPDATE_WAIT, INSTANCE_NAME, run(), APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env() (+5 more)

### Community 134 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 135 - "duration"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 136 - "pages/animations.rs"
Cohesion: 0.16
Nodes (12): ReduceMotion, FollowSystem, Off, On, MagnifyStyle, Grow, Lens, MAGNIFY_STYLES (+4 more)

### Community 137 - "application/primary_bar.rs"
Cohesion: 0.20
Nodes (9): anchor(), anchor_in(), apply(), each_monitor_anchors_to_its_own_strip(), prepare(), rect(), restore_cli(), State (+1 more)

### Community 138 - "MonitorInfo"
Cohesion: 0.30
Nodes (8): mon(), perf_sample(), pick(), picks_choice_then_primary_then_first(), rows(), MonitorId, MonitorInfo, ProcessSample

### Community 139 - "items.rs"
Cohesion: 0.22
Nodes (5): connect(), pin_target_text(), pin_target_text_per_kind(), Shared, to_image()

### Community 140 - "DropInput"
Cohesion: 0.15
Nodes (8): DropInput, Drop, Leave, Over, Recycle, DropTarget, Registration, Sink

### Community 141 - "AppId"
Cohesion: 0.08
Nodes (21): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), launched_by(), RunningApp, serde_roundtrip_is_identity(), window_debug_redacts_title(), WindowInfo, PlatformEvent (+13 more)

### Community 142 - "Rgba"
Cohesion: 0.15
Nodes (26): Rgba, String, adapt(), alpha_for(), Backdrop, BLACK, brute(), c() (+18 more)

### Community 143 - "PinnedApp"
Cohesion: 0.51
Nodes (9): PinnedApp, add_pin(), move_pin(), names(), pin(), pins_add_at_end_once(), pins_move_within_bounds_only(), pins_remove_down_to_empty() (+1 more)

### Community 144 - "OpenTarget"
Cohesion: 0.22
Nodes (7): App, OpenTarget, ConfigFolder, Issues, LogFolder, ReleasePage, Repository

### Community 145 - "config/mod.rs"
Cohesion: 0.20
Nodes (6): Animations, Indicators, IndicatorStyle, Dot, Line, FILE_NAME

### Community 146 - "9. Widgets e ícones"
Cohesion: 0.20
Nodes (10): 9.1 O que o Doca oferece, 9.2 Inventário e viabilidade no WinMcDock, 9.3 Modelo mínimo proposto para widgets, 9.4 Prévia editável e página "Itens" no Control Center, 9.5 Widgets criados pelo usuário: risco (evidência observada), 9.6 Ícones, 9.7 Recomendação, 9.8 Custo do Doca medido nesta observação (+2 more)

### Community 148 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 149 - "AppLauncher"
Cohesion: 0.40
Nodes (4): AppLauncher, activate_aumid(), integration_launch_paths(), WindowsPlatform

### Community 150 - "notice.rs"
Cohesion: 0.36
Nodes (7): toast_text(), fresh(), fresh_is_the_newest_unseen_and_counts_the_rest(), Notice, notice(), notice_line(), toast_line()

### Community 151 - "TrayAction"
Cohesion: 0.28
Nodes (7): on_tray_message(), TrayAction, Command, ContextMenuPick, SetAutostart, ShowAbout, ToggleTheme

### Community 153 - "RF-005 Gerenciamento de janelas"
Cohesion: 0.29
Nodes (7): Estados da Dock (hover, pressed, running, attention...), PoC-07 Foco e regras de foreground, PoC-11 Notificacoes e badges de terceiros, SetForegroundWindow e tensao com WS_EX_NOACTIVATE, RF-005 Gerenciamento de janelas, RF-007 Indicadores de execucao, RF-018 Notificacoes e badges

### Community 154 - "schema/control_center.rs"
Cohesion: 0.48
Nodes (4): ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize

### Community 156 - "TrayMenuState"
Cohesion: 0.31
Nodes (6): build_menu(), native_menu_has_layout_flags(), show_menu(), SHOWN, track(), TrayMenuState

### Community 158 - "DockItem"
Cohesion: 0.07
Nodes (28): Drag, DockItem, Clock, Divider, RecycleBin, Search, Settings, ShowDesktop (+20 more)

### Community 159 - "PreviewPainter"
Cohesion: 0.32
Nodes (5): PainterError, InvalidTextFont, painter(), paints_opaque_thumb_boxes_and_a_transparent_margin(), PreviewPainter

### Community 160 - "background"
Cohesion: 0.31
Nodes (5): apply(), background(), post(), send_command(), start_watch()

## Knowledge Gaps
- **349 isolated node(s):** `Dirty`, `Stop`, `DockOptions`, `EmptyRecycleBin`, `OpenRecycleBin` (+344 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 936 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **34 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PlatformResult` connect `audio.rs` to `autostart.rs`, `windows/mic.rs`, `instance.rs`, `tray.rs`, `MonitorInfo`, `recycle_bin.rs`, `DropInput`, `app_windows`, `PrimaryBar`, `AppLauncher`, `icons.rs`, `events.rs`, `TrayMenuState`, `Watch`, `window_manager.rs`, `thumbnail.rs`, `media.rs`, `shell/mod.rs`, `PlatformResult`, `drop_target.rs`, `catalog.rs`, `appbar.rs`, `taskbar.rs`, `SurfaceInput`, `run`, `HWND`, `last_os_error`, `display.rs`, `PlatformError`, `windows/primary_bar.rs`, `desktop.rs`, `shell_keys.rs`, `wndproc`, `PreviewWindow`, `process_stats.rs`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `Config` (e.g. with `Boot` and `Appearance`) actually correct?**
  _`Config` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Dirty`, `Stop`, `DockOptions` to the rest of the system?**
  _349 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `windows/mic.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06578947368421052 - nodes in this community are weakly interconnected._
- **Why does `RgbaImage` connect `RgbaImage` to `icons/mod.rs`, `recycle_bin.rs`, `items.rs`, `AppId`, `icons.rs`, `application/island.rs`, `normalize.rs`, `application/preview.rs`, `media.rs`, `dock_painter.rs`, `shell/mod.rs`, `presentation/control_center.rs`, `application/preview.rs`, `island_painter.rs`, `tile.rs`, `preview_painter.rs`, `cache.rs`, `.open`, `dock_painter/tests.rs`, `Island`, `AppId`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `Rgba` (e.g. with `.fill_rrect()` and `.stroke_rrect()`) actually correct?**
  _`Rgba` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `Design System and Brand` be split into smaller, more focused modules?**
  _Cohesion score 0.14492753623188406 - nodes in this community are weakly interconnected._