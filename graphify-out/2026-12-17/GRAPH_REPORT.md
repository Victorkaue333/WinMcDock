# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 167 files · ~183,973 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 3374 nodes · 8408 edges · 161 communities (129 shown, 32 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 459 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `46e01b29`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- PinnedApp
- windows/mic.rs
- ADR-003 Slint como framework de UI e licenca
- CLAUDE.md - instrucoes completas para agentes
- Design System and Brand
- Architecture and Contracts
- Referencias visuais do mantenedor (assets, alta fidelidade, inspiracao)
- SurfaceInput
- Control Center Wireframes
- tray.rs
- recycle_bin.rs
- Popover Wireframes
- Language
- store.rs
- MenuAction
- Brand Logos and Apple Dock
- old_path
- WindowId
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
- DockItem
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
- DropTarget
- text.rs
- SurfaceInput
- updater.rs
- Ctx
- ADR-015 Pipeline de icones (Native/Rounded/Glass), cache
- .card_content
- doc/README.md (indice da documentacao)
- run
- Config
- pathbuf
- update.rs
- Modulo platform (PAL, traits e Capabilities)
- shell/updater.rs
- Item
- PlatformResult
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
- run_watch
- UpdateError
- Marco 0.1.0 (Windows x64, Fases 1 a 3)
- DockTokens
- translate
- PlatformError
- preview_painter.rs
- render_test.rs
- cache.rs
- instance.rs
- GUID
- items.rs
- desktop.rs
- shell_keys.rs
- dock_painter/tests.rs
- Island
- .kick
- Symbol
- diff
- Version
- core/media.rs
- windows/primary_bar.rs
- BgraFrame
- AppId
- dev-live.ps1
- PreviewWindow
- UpdateView
- IslandButton
- MicActivity
- process_stats.rs
- autostart.rs
- icons/mod.rs
- shapes.rs
- HoverAction
- taskbar_pins.rs
- LaunchAnim
- Ev
- window_info
- FrameLayout
- PhysicalRect
- Layout
- super
- DropInput
- PlatformEvent
- Rgba
- SystemSurface
- OpenTarget
- PreviewPainter
- 9. Widgets e ícones
- RotatingFile
- LevelBars
- Surface
- Surface
- about.rs
- live_thumbnail_in_layered_popup
- RF-005 Gerenciamento de janelas
- pages/system.rs
- Ctx<'_>
- SystemControlKind
- dock_painter.rs

## God Nodes (most connected - your core abstractions)
1. `PlatformResult` - 166 edges
2. `Config` - 86 edges
3. `RgbaImage` - 79 edges
4. `AppId` - 78 edges
5. `Rgba` - 58 edges
6. `App` - 53 edges
7. `WindowId` - 53 edges
8. `PinnedApp` - 51 edges
9. `Island` - 46 edges
10. `Command` - 43 edges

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
- 2-file cycle: `desktop/src/config/schema/animations.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/animations.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/core/command.rs -> desktop/src/core/dock.rs -> desktop/src/core/command.rs`
- 2-file cycle: `desktop/src/application/mod.rs -> desktop/src/application/paths.rs -> desktop/src/application/mod.rs`
- 2-file cycle: `desktop/src/application/shell/drag.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag.rs`
- 2-file cycle: `desktop/src/application/shell/icons.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons.rs`
- 2-file cycle: `desktop/src/config/schema/appearance.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/appearance.rs`
- 2-file cycle: `desktop/src/config/schema/mod.rs -> desktop/src/config/schema/monitors.rs -> desktop/src/config/schema/mod.rs`
- 2-file cycle: `desktop/src/core/image.rs -> desktop/src/core/mod.rs -> desktop/src/core/image.rs`
- 2-file cycle: `desktop/src/presentation/control_center.rs -> desktop/src/presentation/control_center/update_view.rs -> desktop/src/presentation/control_center.rs`
- 2-file cycle: `desktop/src/config/schema/behavior.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/behavior.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/config/schema/icons.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/icons.rs`
- 2-file cycle: `desktop/src/config/schema/indicators.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/indicators.rs`
- 2-file cycle: `desktop/src/config/schema/magnification.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/magnification.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/animations.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/appearance.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/general.rs -> desktop/src/presentation/control_center/mapping.rs`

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

## Communities (161 total, 32 thin omitted)

### Community 0 - "PinnedApp"
Cohesion: 0.07
Nodes (47): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), launched_by(), PinnedApp, serde_roundtrip_is_identity(), window_debug_redacts_title(), app(), app_names() (+39 more)

### Community 1 - "windows/mic.rs"
Cohesion: 0.08
Nodes (23): MicActivity, active_app(), cpu_time(), DeviceEvents, exe_description_from_version_resource(), file_description(), mic_activity_capability(), MicWatch (+15 more)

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

### Community 7 - "SurfaceInput"
Cohesion: 0.12
Nodes (18): PointerButton, Left, Middle, Right, SurfaceInput, DpiChanged, Leave, Move (+10 more)

### Community 8 - "Control Center Wireframes"
Cohesion: 0.28
Nodes (19): Control Center: Geral (startup, auto-hide, language, reset), Control Center sidebar navigation (11 sections + search), Dock live preview panel (pill dock, app tiles, MIC POR NET VOL, clock), Disclaimer: illustrative values, capabilities depend on platform, no real integration, Settings row component (category label, title, toggle/slider/dropdown/chevron), Control Center: Aparencia (theme, Modern Glass, opacity 65%, blur 24 DIP), Modern Glass material with opacity/blur/accent controls, Control Center: Layout (icon size 32, height 54, radius 16, spacing 6, position, margin 8 DIP) (+11 more)

### Community 9 - "tray.rs"
Cohesion: 0.04
Nodes (13): ICON_RESOURCE_ID, ICON_UID, MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER, MENU_HIDE_DOCK, MENU_OPEN_SETTINGS (+5 more)

### Community 10 - "recycle_bin.rs"
Cohesion: 0.07
Nodes (9): create_window(), empty(), icon(), is_full(), open(), reads_state_and_icons(), recycle(), Watch (+1 more)

### Community 11 - "Popover Wireframes"
Cohesion: 0.18
Nodes (13): Wireframe: App context menu popover (Abrir, Nova janela, Fixar/desafixar, Fechar janela), Wireframe: App search popover (Pesquisa de aplicativos), Auxiliary popover pattern: dark rounded card, title, stacked row items, anchored above the dock, Wireframe: Calendar popover (Dezembro 2026, date settings), Floating dock bar: app icons with running dots plus tray (MIC, POR, NET, VOL, clock 20:30), Wireframe: Dynamic Island popover (contextual info, playback/volume, future temporary expansion), Wireframe: Hidden icons popover (platform items, settings access, fallback), Wireframe: Media player popover (album art, track, prev/pause/next) (+5 more)

### Community 12 - "Language"
Cohesion: 0.12
Nodes (15): IndicatorStyle, Dot, Line, MagnifyStyle, Grow, Lens, Language, En (+7 more)

### Community 13 - "store.rs"
Cohesion: 0.11
Nodes (32): ConfigError, Io, Serialize, Behavior, SCHEMA_VERSION, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults() (+24 more)

### Community 14 - "MenuAction"
Cohesion: 0.13
Nodes (22): AppMenuFacts, click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore (+14 more)

### Community 15 - "Brand Logos and Apple Dock"
Cohesion: 0.20
Nodes (10): Pixel icon: bright blue window orbs on dock, Logo Pixel WinMcDock 2 (dark, glowing blue), Logo Pixel WinMcDock 3 (light, horizontal wordmark), Apple classic macOS Dock reference, Apple modern Dock annotated reference (pt-BR), Dock sections: Finder, launchpad, apps, recents, files/trash divider, Floating rounded translucent dock bar with app icons and running-indicator dots, Dark variant with neon blue glow (+2 more)

### Community 16 - "old_path"
Cohesion: 0.28
Nodes (14): cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back(), roll_back(), running_exe_can_be_swapped_and_rolled_back(), sibling() (+6 more)

### Community 17 - "WindowId"
Cohesion: 0.18
Nodes (13): RunningApp, WindowId, WindowInfo, group_running(), window_icon_resource(), app_windows(), ComApartment, existing() (+5 more)

### Community 18 - "Distribution and CI"
Cohesion: 0.33
Nodes (6): ADR-011 Distribuicao via GitHub Releases, ADR-014 CI/CD com GitHub Actions, RF-024 Distribuicao via GitHub Releases, RNF-019 Portabilidade de codigo (CI Windows+Linux), Quality gates (fmt, clippy, test, build), Politica de dependencias e licencas

### Community 19 - "High-Fidelity Dock"
Cohesion: 0.40
Nodes (5): Dock ref 01: pill glass bar on black with colored reflections, High-fidelity: floating dock over desktop wallpaper above native taskbar, High-fidelity: frosted glass dock variant, High-fidelity: minimal glass dock variant, Floating glass pill dock bar (rounded capsule, translucent, rim light)

### Community 20 - "logging.rs"
Cohesion: 0.18
Nodes (9): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), DiagnosticsError, AlreadyInitialized (+1 more)

### Community 21 - "icons.rs"
Cohesion: 0.06
Nodes (26): alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract(), hicon_to_rgba() (+18 more)

### Community 22 - "application/island.rs"
Cohesion: 0.09
Nodes (21): ANIM_FRAME, DWELL, EQ_FRAME, LEAVE_DELAY, MeterWorker, MIC_SHOW, MORPH, notice() (+13 more)

### Community 23 - "Colorful Dock and Badges"
Cohesion: 0.50
Nodes (4): Dock ref 03: bar with rounded-square icon tiles and rim light, High-fidelity: colorful glass dock variant (icon tiles), Notification badge on app icon (9+, 3), Running-app indicator dots under icons

### Community 24 - "Muse Settings Refs"
Cohesion: 0.50
Nodes (4): Muse settings window, dark theme, Muse settings window, light theme, Same settings surface in dark and light themes with blue accent, Settings layout: icon sidebar with selected pill, rounded card sections in content pane

### Community 25 - "events.rs"
Cohesion: 0.06
Nodes (26): diff_tracks_create_change_destroy(), drain_commands(), emit_action(), group_running_keeps_first_seen_order(), HOOK_RANGES, info(), integration_events_latency_and_clean_shutdown(), live_hooks() (+18 more)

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
Cohesion: 0.08
Nodes (12): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+4 more)

### Community 50 - "magnify.rs"
Cohesion: 0.06
Nodes (55): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+47 more)

### Community 51 - "normalize.rs"
Cohesion: 0.13
Nodes (36): add_hairline(), alpha(), bbox(), bench_normalize_256_to_64(), blit_over(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles() (+28 more)

### Community 53 - "window_manager.rs"
Cohesion: 0.04
Nodes (14): app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), is_app_window() (+6 more)

### Community 54 - "thumbnail.rs"
Cohesion: 0.05
Nodes (11): APP_ICON_ID, CLASS, DEFAULT_DPI, MK_BUTTONS, WM_FLUSH_INPUT, CLASS, CLASS_NAME, register_class() (+3 more)

### Community 55 - "application/preview.rs"
Cohesion: 0.15
Nodes (17): background(), dismiss(), FADE_FRAME, hover(), post(), Preview, Shown, Target (+9 more)

### Community 56 - "media.rs"
Cohesion: 0.13
Nodes (15): command(), cpu_time(), current_cover(), current_media(), current_session(), current_thumbnail(), manager(), MAX_THUMBNAIL_BYTES (+7 more)

### Community 57 - "DockItem"
Cohesion: 0.14
Nodes (20): pointer_maps_to_the_item_the_painter_hits(), DockItem, App, Clock, Divider, RecycleBin, Search, Settings (+12 more)

### Community 58 - "shell/mod.rs"
Cohesion: 0.08
Nodes (28): Boot, compose(), shutdown(), Drag, ANIM_BOUNCE, ANIM_DRAG, ANIM_HUD, ANIM_MAGNIFY (+20 more)

### Community 59 - "PlatformResult"
Cohesion: 0.10
Nodes (21): ask_notification_access(), access(), ask_notification_access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch (+13 more)

### Community 60 - "drop_target.rs"
Cohesion: 0.10
Nodes (8): all_files(), APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), file_paths(), pinnable(), rejects_documents_folders_and_empty(), shell_items()

### Community 61 - "catalog.rs"
Cohesion: 0.13
Nodes (10): build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw(), real_catalog() (+2 more)

### Community 62 - "probe.rs"
Cohesion: 0.09
Nodes (18): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, capabilities(), BACKDROP_MIN_BUILD, battery_flags() (+10 more)

### Community 63 - "presentation/control_center.rs"
Cohesion: 0.10
Nodes (15): apply_language(), CatalogApp, ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks, fold() (+7 more)

### Community 64 - "Análise competitiva: Doca"
Cohesion: 0.12
Nodes (16): 10.1 Anatomia e estados da Ilha, 10.2 Fontes de dados no WinMcDock e classificação, 10.3 Custo medido do Doca, 10.4 Proposta: HUD de volume do WinMcDock (0.1.0 se couber), 10.5 A Ilha para o WinMcDock: notas de backlog, 10.6 Não observado, 10. Ilha, mídia e volume, 1. O que o Doca é (+8 more)

### Community 65 - "live.rs"
Cohesion: 0.10
Nodes (25): monitor_target_roundtrips_and_falls_back(), MonitorTarget, All, Monitor, Primary, ALL_MONITORS, connect(), cores() (+17 more)

### Community 66 - "launch.rs"
Cohesion: 0.06
Nodes (29): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), Animation, Continuous, Until (+21 more)

### Community 67 - ".command"
Cohesion: 0.08
Nodes (16): explorer_restarted(), App, App, App, App, App, log_err(), quit_loop() (+8 more)

### Community 68 - "view.rs"
Cohesion: 0.08
Nodes (47): app_item(), app_of(), bgra_premul_to_rgba(), blank_icon_falls_back_to_the_next_source(), blank_icons_are_detected(), context_menu_model(), default_pins(), default_pins_pick_by_identity_in_order() (+39 more)

### Community 69 - "appbar.rs"
Cohesion: 0.07
Nodes (14): AppBar, appbar_data(), AppBarNotice, FullScreen, Moved, None, MAX_BARS, monitor_rect() (+6 more)

### Community 70 - "taskbar.rs"
Cohesion: 0.08
Nodes (40): CALLS, every_panic_runs_cleanups(), install_panic_hook(), register_crash_cleanup(), run_crash_cleanups(), Active, ACTIVE, appbar_data() (+32 more)

### Community 71 - "DropTarget"
Cohesion: 0.20
Nodes (3): DropTarget, DropTarget_Impl, Sink

### Community 72 - "text.rs"
Cohesion: 0.16
Nodes (8): CACHE_LIMIT, FontKind, Symbols, Text, Fonts, Glyph, size_key(), ellipsize()

### Community 73 - "SurfaceInput"
Cohesion: 0.12
Nodes (7): bounds_must_match_frame(), CLASS_NAME, DockWindow, manual_layered_window_behaviour(), register_class(), Surface, validate_bounds()

### Community 74 - "updater.rs"
Cohesion: 0.05
Nodes (11): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS, SEND_TIMEOUT_MS, sha256_matches_known_vectors_across_chunks() (+3 more)

### Community 75 - "Ctx"
Cohesion: 0.25
Nodes (3): Ctx, Slot, volume_bars()

### Community 76 - "ADR-015 Pipeline de icones (Native/Rounded/Glass), cache"
Cohesion: 0.14
Nodes (16): ADR-005 Persistencia JSON versionado, gravacao atomica, ADR-015 Pipeline de icones (Native/Rounded/Glass), cache, Estilos de icone Native, Rounded, Glass, PoC-05 Icones em alta resolucao (Shell), PoC-06 Identidade de app e agrupamento, RF-003 Icones reais dos aplicativos, RF-004 Gerenciamento de aplicativos, RF-008 Menu de contexto (+8 more)

### Community 77 - ".card_content"
Cohesion: 0.24
Nodes (6): rrect(), Ctx, ellipsize(), fade(), Layout, Rect

### Community 78 - "doc/README.md (indice da documentacao)"
Cohesion: 0.15
Nodes (12): DESIGN.md (design system), Identidade da marca pixel art (simbolo da Dock), Paleta e tokens semanticos (Brand Blue 0088F5), Temas Dark Glass, Light, System, Adaptive Glass, Tokens de design em DIP (preliminares), Matriz de compatibilidade Windows/X11/Wayland, Regressao visual com baseline aprovada, doc/README.md (indice da documentacao) (+4 more)

### Community 79 - "run"
Cohesion: 0.17
Nodes (11): ActionSink, Context, install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread, run() (+3 more)

### Community 80 - "Config"
Cohesion: 0.05
Nodes (28): Settings, magnify_params(), motion_policy(), tokens_for(), Config, sanitize_clamps_and_reports(), close(), default_roundtrip_is_identity() (+20 more)

### Community 81 - "pathbuf"
Cohesion: 0.21
Nodes (13): AFTER_UPDATE_WAIT, INSTANCE_NAME, run(), APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env() (+5 more)

### Community 82 - "update.rs"
Cohesion: 0.11
Nodes (33): ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix(), EXE_ASSET (+25 more)

### Community 83 - "Modulo platform (PAL, traits e Capabilities)"
Cohesion: 0.17
Nodes (10): Convencoes de codigo Rust (rustfmt, clippy, sem unwrap, SAFETY), Quality gates planejados (fmt, clippy, test, build --locked, cargo deny), Adapter platform/linux (Fase 7), Adapter platform/windows (unsafe e FFI isolados), Capabilities: Suportado, Degradado, Indisponivel, Modulo platform (PAL, traits e Capabilities), Dock unificada: apps, indicadores, controles, relogio no mesmo container, Problema: limitacoes da barra de tarefas do Windows (+2 more)

### Community 84 - "shell/updater.rs"
Cohesion: 0.25
Nodes (7): background(), post(), App, check(), install(), Updater, UpdateOffer

### Community 85 - "Item"
Cohesion: 0.09
Nodes (24): build_menu(), delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), Item, About, Autostart, CheckUpdates (+16 more)

### Community 86 - "PlatformResult"
Cohesion: 0.10
Nodes (10): AppCatalog, Autostart, DockSurface, IconSource, PlatformResult, SystemAudio, WindowManager, WindowsPlatform (+2 more)

### Community 87 - "island_painter.rs"
Cohesion: 0.08
Nodes (25): load_fonts(), app_label(), c(), format_time(), frame_size(), IslandFonts, IslandMetrics, IslandPainter (+17 more)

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
Cohesion: 0.07
Nodes (30): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+22 more)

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
Cohesion: 0.12
Nodes (15): collect_monitor(), DEFAULT_DPI, from_wide(), handles(), id_is_stable_and_ignores_padding(), monitor_id(), monitor_info(), monitor_info_ex() (+7 more)

### Community 96 - "ADR-004 Camada platform/ com Capabilities"
Cohesion: 0.50
Nodes (5): ADR-004 Camada platform/ com Capabilities, Capabilities e fallbacks (Suportado/Degradado/Indisponivel), RF-022 Capacidades de plataforma e fallback, STACK.md (stack e licencas), Tecnologias aprovadas (Rust, serde, tracing, windows-rs)

### Community 97 - "RgbaImage"
Cohesion: 0.14
Nodes (8): RgbaImage, decode(), encode(), Entry, IconCache, IconKey, Reader, Reader<'a>

### Community 98 - "run_watch"
Cohesion: 0.22
Nodes (11): bind(), Bound, MediaWatch, Msg, Changed, SessionChanged, Stop, run_watch() (+3 more)

### Community 99 - "UpdateError"
Cohesion: 0.09
Nodes (26): expected_sha256(), parse_hex32(), sums_accept_text_and_binary_mode_and_any_case(), sums_refuse_missing_malformed_and_duplicate_lines(), UpdateError, ChecksumMismatch, ChecksumMissing, HttpStatus (+18 more)

### Community 100 - "Marco 0.1.0 (Windows x64, Fases 1 a 3)"
Cohesion: 0.67
Nodes (3): Marco 0.1.0 (Windows x64, Fases 1 a 3), Roadmap de fases 0 a 7, Recomendacoes para a v0.1.0

### Community 101 - "DockTokens"
Cohesion: 0.15
Nodes (3): DockTokens, Metrics, .DEFAULT

### Community 102 - "translate"
Cohesion: 0.24
Nodes (10): dpi_comes_from_low_word(), dpi_from_wparam(), lp(), lparam_point(), lparam_point_is_signed(), shared_of(), translate(), wheel_delta() (+2 more)

### Community 103 - "PlatformError"
Cohesion: 0.10
Nodes (17): AppLauncher, PlatformError, Denied, Io, NotFound, Os, Unavailable, activate_aumid() (+9 more)

### Community 104 - "preview_painter.rs"
Cohesion: 0.13
Nodes (29): CardRects, cards_sit_side_by_side_inside_the_panel(), cross(), draw_icon(), DWELL, fill_rrect(), fit(), fit_keeps_aspect_and_never_upscales() (+21 more)

### Community 105 - "render_test.rs"
Cohesion: 0.18
Nodes (8): PAGE_IDS, Headless, render_pages_headless(), crc32(), memory_mb(), open_switch_theme_close_and_measure(), snapshot(), write_png()

### Community 106 - "cache.rs"
Cohesion: 0.20
Nodes (17): disk_roundtrip_and_stamp_invalidation(), EXT, get(), hash_is_stable_and_key_sensitive(), img(), key(), lru_evicts_by_byte_limit(), MAGIC (+9 more)

### Community 107 - "instance.rs"
Cohesion: 0.15
Nodes (8): ACTIVATE_MESSAGE, WINDOW_CLASS, acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 109 - "items.rs"
Cohesion: 0.24
Nodes (5): connect(), pin_target_text(), pin_target_text_per_kind(), Shared, to_image()

### Community 110 - "desktop.rs"
Cohesion: 0.20
Nodes (3): DesktopToggle, manual_toggle_desktop_once(), WindowsPlatform

### Community 111 - "shell_keys.rs"
Cohesion: 0.06
Nodes (19): chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), decoded(), foreground_class(), open(), open_flyout(), reveal_hidden_taskbar() (+11 more)

### Community 112 - "dock_painter/tests.rs"
Cohesion: 0.22
Nodes (23): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon() (+15 more)

### Community 113 - "Island"
Cohesion: 0.16
Nodes (8): apply(), background(), Island, poll_notices(), post(), start_mic_watch(), start_watch(), with_island()

### Community 114 - ".kick"
Cohesion: 0.13
Nodes (8): App, App, drag_started(), DRAG_THRESHOLD_PX, DragZones, insertion_and_unpin_thresholds(), insertion_index(), leaves_dock()

### Community 115 - "Symbol"
Cohesion: 0.14
Nodes (13): Symbol, Battery, Language, Microphone, Muted, Network, Search, Settings (+5 more)

### Community 116 - "diff"
Cohesion: 0.53
Nodes (6): Change, Changed, Created, Destroyed, None, diff()

### Community 117 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 118 - "core/media.rs"
Cohesion: 0.25
Nodes (5): debug_hides_text(), MediaSnapshot, position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 119 - "windows/primary_bar.rs"
Cohesion: 0.08
Nodes (19): CLEANUPS, callback_message(), create_window(), Extra, ExtraStrips, Host, PrimaryBar, PrimaryBarEvent (+11 more)

### Community 121 - "AppId"
Cohesion: 0.09
Nodes (10): App, file_stamp(), IconJob, spawn_icon_worker(), icon_style(), pin_for_running(), running_pins_keep_identity_and_pick_a_launchable_target(), AppId (+2 more)

### Community 122 - "dev-live.ps1"
Cohesion: 0.60
Nodes (3): Invoke-Build(), Restart-Dock(), Write-Step()

### Community 124 - "UpdateView"
Cohesion: 0.09
Nodes (17): check_results_map_to_page_states(), offer(), UpdateFailure, BadRelease, Network, NotWritable, Other, RateLimited (+9 more)

### Community 125 - "IslandButton"
Cohesion: 0.14
Nodes (13): send_command(), BUTTONS, Content, hit_test(), IslandButton, Next, OpenNotice, PlayPause (+5 more)

### Community 126 - "MicActivity"
Cohesion: 0.29
Nodes (8): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), mic_line(), mic_line_names_the_first_app_and_counts_the_rest(), MicApp, name_prefers_session_then_stem()

### Community 127 - "process_stats.rs"
Cohesion: 0.08
Nodes (8): ComApartment, os_err(), current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 128 - "autostart.rs"
Cohesion: 0.15
Nodes (8): builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME, WindowsPlatform

### Community 129 - "icons/mod.rs"
Cohesion: 0.21
Nodes (13): DEFAULT_MEMORY_LIMIT_BYTES, TileTheme, Dark, Light, axis_weights(), PremulImage, red_edge_has_no_dark_halo(), resize() (+5 more)

### Community 130 - "shapes.rs"
Cohesion: 0.23
Nodes (3): color(), draw_symbol(), solid()

### Community 131 - "HoverAction"
Cohesion: 0.13
Nodes (17): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+9 more)

### Community 132 - "taskbar_pins.rs"
Cohesion: 0.17
Nodes (14): is_file_path(), display_name(), exe_target(), exe_target_for(), exe_targets_by_aumid(), EXPLORER_AUMID, Link, link() (+6 more)

### Community 133 - "LaunchAnim"
Cohesion: 0.26
Nodes (7): curves_stay_subtle_and_in_range(), end_after_finishes_the_running_cycle(), every_curve_rests_at_cycle_boundaries_and_moves_inside(), LaunchAnim, ms(), hud_opacity(), hud_timing()

### Community 134 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 135 - "window_info"
Cohesion: 0.35
Nodes (10): emit(), emit_snapshot(), exclude_pid(), reconcile(), win_event_proc(), traits_of(), window_aumid(), window_id() (+2 more)

### Community 136 - "FrameLayout"
Cohesion: 0.31
Nodes (5): FrameLayout, HitTarget, Capsule, Item, Rect

### Community 137 - "PhysicalRect"
Cohesion: 0.17
Nodes (19): mon(), perf_sample(), pick(), picks_choice_then_primary_then_first(), rows(), anchor(), anchor_in(), apply() (+11 more)

### Community 138 - "Layout"
Cohesion: 0.33
Nodes (5): Layout, .BAR_PADDING, .BOTTOM_MARGIN, .ICON_SIZE, .ICON_SPACING

### Community 139 - "super"
Cohesion: 0.06
Nodes (19): Animations, rgba_roundtrip_and_validation(), ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize, Icons, IconStyle (+11 more)

### Community 140 - "DropInput"
Cohesion: 0.22
Nodes (7): DropInput, Drop, Leave, Over, Recycle, Registration, TrashZone

### Community 141 - "PlatformEvent"
Cohesion: 0.10
Nodes (20): PlatformEvent, ClockTick, DpiChanged, ExplorerRestarted, ForegroundChanged, MonitorsChanged, PowerResumed, RecycleBinChanged (+12 more)

### Community 142 - "Rgba"
Cohesion: 0.07
Nodes (54): Appearance, CornerRadiusMode, Capsule, Fixed, Preset, ClassicFrosted, Minimal, ModernGlass (+46 more)

### Community 143 - "SystemSurface"
Cohesion: 0.22
Nodes (8): SystemSurface, Bluetooth, InputSwitcher, NetworkSettings, QuickSettings, SoundOutput, SoundSettings, VolumeMixer

### Community 144 - "OpenTarget"
Cohesion: 0.22
Nodes (7): App, OpenTarget, ConfigFolder, Issues, LogFolder, ReleasePage, Repository

### Community 145 - "PreviewPainter"
Cohesion: 0.32
Nodes (5): PainterError, InvalidTextFont, painter(), paints_opaque_thumb_boxes_and_a_transparent_margin(), PreviewPainter

### Community 146 - "9. Widgets e ícones"
Cohesion: 0.20
Nodes (10): 9.1 O que o Doca oferece, 9.2 Inventário e viabilidade no WinMcDock, 9.3 Modelo mínimo proposto para widgets, 9.4 Prévia editável e página "Itens" no Control Center, 9.5 Widgets criados pelo usuário: risco (evidência observada), 9.6 Ícones, 9.7 Recomendação, 9.8 Custo do Doca medido nesta observação (+2 more)

### Community 148 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 152 - "live_thumbnail_in_layered_popup"
Cohesion: 0.13
Nodes (12): manual_level_bars_cost(), pump(), class_of(), cpu_time(), frame(), live_thumbnail_in_layered_popup(), pump_for(), Shared (+4 more)

### Community 153 - "RF-005 Gerenciamento de janelas"
Cohesion: 0.29
Nodes (7): Estados da Dock (hover, pressed, running, attention...), PoC-07 Foco e regras de foreground, PoC-11 Notificacoes e badges de terceiros, SetForegroundWindow e tensao com WS_EX_NOACTIVATE, RF-005 Gerenciamento de janelas, RF-007 Indicadores de execucao, RF-018 Notificacoes e badges

### Community 154 - "pages/system.rs"
Cohesion: 0.67
Nodes (3): probe_reasons_are_all_translated(), reason_code(), REASON_OTHER

### Community 158 - "SystemControlKind"
Cohesion: 0.25
Nodes (8): SystemControlKind, .ALL, Battery, Language, Microphone, Network, TrayOverflow, Volume

### Community 159 - "dock_painter.rs"
Cohesion: 0.17
Nodes (5): DockPainter, ICON_SIZES_PER_APP, IconEntry, scaled_icon(), vgrad()

## Knowledge Gaps
- **360 isolated node(s):** `Launch`, `Minimize`, `Pin`, `OpenRecycleBin`, `EmptyRecycleBin` (+355 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 965 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **32 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PlatformResult` connect `PlatformResult` to `autostart.rs`, `windows/mic.rs`, `tray.rs`, `recycle_bin.rs`, `DropInput`, `PlatformEvent`, `WindowId`, `icons.rs`, `events.rs`, `audio.rs`, `window_manager.rs`, `thumbnail.rs`, `media.rs`, `shell/mod.rs`, `PlatformResult`, `drop_target.rs`, `catalog.rs`, `appbar.rs`, `taskbar.rs`, `SurfaceInput`, `run`, `Item`, `display.rs`, `run_watch`, `PlatformError`, `instance.rs`, `desktop.rs`, `shell_keys.rs`, `windows/primary_bar.rs`, `PreviewWindow`, `process_stats.rs`?**
  _High betweenness centrality (0.069) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `Config` (e.g. with `Boot` and `Behavior`) actually correct?**
  _`Config` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Launch`, `Minimize`, `Pin` to the rest of the system?**
  _360 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `PinnedApp` be split into smaller, more focused modules?**
  _Cohesion score 0.06993006993006994 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `PinnedApp`, `.command`, `view.rs`, `pages/system.rs`, `render_test.rs`, `super`, `Language`, `store.rs`, `Rgba`, `items.rs`, `Island`, `magnify.rs`, `application/island.rs`, `about.rs`, `shell/mod.rs`, `presentation/control_center.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `Rgba` (e.g. with `.fill_rrect()` and `.stroke_rrect()`) actually correct?**
  _`Rgba` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `windows/mic.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0786308973172988 - nodes in this community are weakly interconnected._