# Graph Report - WinMcDock  (2026-12-16)

## Corpus Check
- 110 files · ~141,353 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 21 file(s) not represented in the graph (top: .slint 13, (none) 3, .ico 1)

## Summary
- 2542 nodes · 5877 edges · 124 communities (101 shown, 23 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 325 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bbb0bd15`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- dock.rs
- LaunchTarget
- ADR-003 Slint como framework de UI e licenca
- CLAUDE.md - instrucoes completas para agentes
- Design System and Brand
- Architecture and Contracts
- Referencias visuais do mantenedor (assets, alta fidelidade, inspiracao)
- instance.rs
- Control Center Wireframes
- tray.rs
- app.rs
- Popover Wireframes
- Config
- store.rs
- mapping.rs
- Brand Logos and Apple Dock
- Theme
- render_test.rs
- Distribution and CI
- High-Fidelity Dock
- application/mod.rs
- icons.rs
- Island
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
- dock_window.rs
- WindowId
- media.rs
- DockTokens
- shell.rs
- PlatformResult
- drop_target.rs
- catalog.rs
- probe.rs
- PlatformEvent
- Análise competitiva: Doca
- WindowId
- autostart.rs
- dock_painter.rs
- view.rs
- appbar.rs
- taskbar.rs
- PlatformThread
- text.rs
- DockWindow
- updater.rs
- Ctx
- ADR-015 Pipeline de icones (Native/Rounded/Glass), cache
- .card_content
- doc/README.md (indice da documentacao)
- translate
- translate
- Item
- update.rs
- Modulo platform (PAL, traits e Capabilities)
- island.rs
- on_tray_message
- os_error
- island_painter.rs
- ADR-008 Material de vidro via DWM documentado + fallback
- PoC-03 Click-through da area transparente
- DESIGN.md secoes 2.1-2.3 e 13-15 adicionadas (referencias, marca pixel art, paleta, Control Center)
- Command
- Referencias de alta fidelidade (conceitos de Dock)
- ADR-003 Slint como UI (Proposta, depende de PoC e licenca)
- RF-017 Persistencia local
- tile.rs
- ADR-004 Camada platform/ com Capabilities
- RgbaImage
- duration
- UpdateError
- Marco 0.1.0 (Windows x64, Fases 1 a 3)
- MenuAction
- AppId
- recycle_bin.rs
- Ev
- .open
- cache.rs
- Symbol
- diff
- mic.rs
- download_verified
- shell_keys.rs
- dock_painter/tests.rs
- icons/mod.rs
- old_path
- TrayAction
- LevelBars
- Version
- duration
- PointerButton
- Capabilities
- dev-live.ps1
- TileTheme

## God Nodes (most connected - your core abstractions)
1. `PlatformResult` - 135 edges
2. `App` - 80 edges
3. `RgbaImage` - 70 edges
4. `AppId` - 60 edges
5. `Config` - 45 edges
6. `PinnedApp` - 43 edges
7. `WindowId` - 40 edges
8. `Rgba` - 39 edges
9. `DockState` - 36 edges
10. `Command` - 36 edges

## Surprising Connections (you probably didn't know these)
- `Regra: Dock e um unico container com apps e controles, sem icones placeholder` --semantically_similar_to--> `Dock unificada: apps, indicadores, controles, relogio no mesmo container`  [INFERRED] [semantically similar]
  assets/references/README.md → doc/BRIEFING.md
- `Handles e FFI: RAII, unsafe so em platform/windows, SAFETY` --semantically_similar_to--> `Politica de unsafe e FFI (SAFETY, RAII)`  [INFERRED] [semantically similar]
  SECURITY.md → doc/ARCHITECTURE.md
- `Proposta de valor: fidelidade visual, nativo e leve, integracao real, privacidade, honestidade tecnica` --semantically_similar_to--> `Identidade visual propria inspirada na Dock da Apple`  [INFERRED] [semantically similar]
  PROJECT_CONTEXT.md → doc/BRIEFING.md
- `Restricoes tecnicas (nativo, sem admin, sem injecao, APIs documentadas)` --semantically_similar_to--> `Stack proibida (Electron, Tauri/WebView2, React, Node, backend local, banco)`  [INFERRED] [semantically similar]
  doc/BRIEFING.md → CLAUDE.md
- `Recuperacao: restaurar barra nativa em saida, panic e TaskbarCreated` --implements--> `Coexistencia com a barra nativa (ADR-009)`  [INFERRED]
  SECURITY.md → doc/ARCHITECTURE.md

## Import Cycles
- 2-file cycle: `desktop/src/core/dock.rs -> desktop/src/core/mod.rs -> desktop/src/core/dock.rs`
- 2-file cycle: `desktop/src/core/image.rs -> desktop/src/core/mod.rs -> desktop/src/core/image.rs`
- 2-file cycle: `desktop/src/core/command.rs -> desktop/src/core/dock.rs -> desktop/src/core/command.rs`
- 2-file cycle: `desktop/src/presentation/control_center.rs -> desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/icons/mod.rs -> desktop/src/icons/normalize.rs -> desktop/src/icons/mod.rs`
- 2-file cycle: `desktop/src/icons/mod.rs -> desktop/src/icons/resample.rs -> desktop/src/icons/mod.rs`
- 2-file cycle: `desktop/src/icons/normalize.rs -> desktop/src/icons/tile.rs -> desktop/src/icons/normalize.rs`
- 2-file cycle: `desktop/src/application/mod.rs -> desktop/src/application/paths.rs -> desktop/src/application/mod.rs`
- 2-file cycle: `desktop/src/diagnostics/logging.rs -> desktop/src/diagnostics/mod.rs -> desktop/src/diagnostics/logging.rs`
- 2-file cycle: `desktop/src/diagnostics/mod.rs -> desktop/src/diagnostics/panic.rs -> desktop/src/diagnostics/mod.rs`
- 2-file cycle: `desktop/src/icons/cache.rs -> desktop/src/icons/mod.rs -> desktop/src/icons/cache.rs`
- 3-file cycle: `desktop/src/core/command.rs -> desktop/src/core/dock.rs -> desktop/src/core/mod.rs -> desktop/src/core/command.rs`
- 3-file cycle: `desktop/src/icons/mod.rs -> desktop/src/icons/normalize.rs -> desktop/src/icons/resample.rs -> desktop/src/icons/mod.rs`
- 3-file cycle: `desktop/src/icons/mod.rs -> desktop/src/icons/normalize.rs -> desktop/src/icons/tile.rs -> desktop/src/icons/mod.rs`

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

## Communities (124 total, 23 thin omitted)

### Community 0 - "dock.rs"
Cohesion: 0.21
Nodes (23): app(), app_names(), duplicate_pins_are_dropped(), foreground_is_exclusive(), items_follow_rf002_order(), multiple_windows_group_under_one_item(), names(), out_of_order_events_do_not_create_ghosts() (+15 more)

### Community 1 - "LaunchTarget"
Cohesion: 0.31
Nodes (8): default_pins(), default_pins_pick_by_identity_in_order(), entry(), LaunchTarget, AppUserModelId, Executable, Shortcut, CatalogEntry

### Community 2 - "ADR-003 Slint como framework de UI e licenca"
Cohesion: 0.20
Nodes (14): ADR-003 Slint como framework de UI e licenca, ADR-007 Arquitetura orientada a eventos, render sob demanda, ADR-010 Escolha do renderizador do Slint, ADR-012 Modelo de threads (UI, plataforma, workers), Animacoes por tempo e reducao de movimento, PoC-01 Janela sem borda, topmost, sem foco, HWND, PoC-02 Custo de memoria/CPU/GPU dos renderizadores, Backlog priorizado da Fase 1 (+6 more)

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
Nodes (15): ICON_HWND, ICON_RESOURCE_ID, ICON_UID, load_icon(), MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER (+7 more)

### Community 10 - "app.rs"
Cohesion: 0.21
Nodes (4): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), serde_roundtrip_is_identity(), window_debug_redacts_title()

### Community 11 - "Popover Wireframes"
Cohesion: 0.18
Nodes (13): Wireframe: App context menu popover (Abrir, Nova janela, Fixar/desafixar, Fechar janela), Wireframe: App search popover (Pesquisa de aplicativos), Auxiliary popover pattern: dark rounded card, title, stacked row items, anchored above the dock, Wireframe: Calendar popover (Dezembro 2026, date settings), Floating dock bar: app icons with running dots plus tray (MIC, POR, NET, VOL, clock 20:30), Wireframe: Dynamic Island popover (contextual info, playback/volume, future temporary expansion), Wireframe: Hidden icons popover (platform items, settings access, fallback), Wireframe: Media player popover (album art, track, prev/pause/next) (+5 more)

### Community 12 - "Config"
Cohesion: 0.08
Nodes (24): Animations, Behavior, Config, ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize, Icons (+16 more)

### Community 13 - "store.rs"
Cohesion: 0.13
Nodes (28): ConfigError, Io, Serialize, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults(), future_version_loads_known_fields_and_is_preserved_on_save() (+20 more)

### Community 14 - "mapping.rs"
Cohesion: 0.08
Nodes (35): CornerRadiusMode, Capsule, Fixed, Rgba, rgba_roundtrip_and_validation(), String, add_pin(), BACKGROUND_PRESETS (+27 more)

### Community 15 - "Brand Logos and Apple Dock"
Cohesion: 0.20
Nodes (10): Pixel icon: bright blue window orbs on dock, Logo Pixel WinMcDock 2 (dark, glowing blue), Logo Pixel WinMcDock 3 (light, horizontal wordmark), Apple classic macOS Dock reference, Apple modern Dock annotated reference (pt-BR), Dock sections: Finder, launchpad, apps, recents, files/trash divider, Floating rounded translucent dock bar with app icons and running-indicator dots, Dark variant with neon blue glow (+2 more)

### Community 16 - "Theme"
Cohesion: 0.12
Nodes (28): Appearance, Preset, ClassicFrosted, Minimal, ModernGlass, Solid, Theme, Dark (+20 more)

### Community 17 - "render_test.rs"
Cohesion: 0.13
Nodes (8): PAGE_IDS, Headless, render_pages_headless(), crc32(), memory_mb(), open_switch_theme_close_and_measure(), snapshot(), write_png()

### Community 18 - "Distribution and CI"
Cohesion: 0.33
Nodes (6): ADR-011 Distribuicao via GitHub Releases, ADR-014 CI/CD com GitHub Actions, RF-024 Distribuicao via GitHub Releases, RNF-019 Portabilidade de codigo (CI Windows+Linux), Quality gates (fmt, clippy, test, build), Politica de dependencias e licencas

### Community 19 - "High-Fidelity Dock"
Cohesion: 0.40
Nodes (5): Dock ref 01: pill glass bar on black with colored reflections, High-fidelity: floating dock over desktop wallpaper above native taskbar, High-fidelity: frosted glass dock variant, High-fidelity: minimal glass dock variant, Floating glass pill dock bar (rounded capsule, translucent, rim light)

### Community 20 - "application/mod.rs"
Cohesion: 0.29
Nodes (12): INSTANCE_NAME, run(), APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env(), log_dir() (+4 more)

### Community 21 - "icons.rs"
Cohesion: 0.07
Nodes (21): alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract(), hicon_to_rgba() (+13 more)

### Community 22 - "Island"
Cohesion: 0.25
Nodes (7): apply(), background(), Island, post(), send_command(), start_watch(), with_island()

### Community 23 - "Colorful Dock and Badges"
Cohesion: 0.50
Nodes (4): Dock ref 03: bar with rounded-square icon tiles and rim light, High-fidelity: colorful glass dock variant (icon tiles), Notification badge on app icon (9+, 3), Running-app indicator dots under icons

### Community 24 - "Muse Settings Refs"
Cohesion: 0.50
Nodes (4): Muse settings window, dark theme, Muse settings window, light theme, Same settings surface in dark and light themes with blue accent, Settings layout: icon sidebar with selected pill, rounded card sections in content pane

### Community 25 - "events.rs"
Cohesion: 0.05
Nodes (30): diff_tracks_create_change_destroy(), drain_commands(), emit(), emit_action(), emit_snapshot(), exclude_pid(), group_running_keeps_first_seen_order(), HOOK_RANGES (+22 more)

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
Nodes (13): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+5 more)

### Community 50 - "magnify.rs"
Cohesion: 0.07
Nodes (42): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames(), independent_of_frame_rate(), items() (+34 more)

### Community 51 - "normalize.rs"
Cohesion: 0.14
Nodes (34): alpha(), bbox(), bench_normalize_256_to_64(), blit_over(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles(), fit() (+26 more)

### Community 53 - "window_manager.rs"
Cohesion: 0.04
Nodes (17): app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), is_app_window() (+9 more)

### Community 54 - "dock_window.rs"
Cohesion: 0.04
Nodes (11): APP_ICON_ID, bounds_must_match_frame(), CLASS, CLASS_NAME, DEFAULT_DPI, MK_BUTTONS, register_class(), validate_bounds() (+3 more)

### Community 55 - "WindowId"
Cohesion: 0.20
Nodes (10): click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore, WindowId (+2 more)

### Community 56 - "media.rs"
Cohesion: 0.07
Nodes (27): MediaSnapshot, bind(), Bound, command(), cpu_time(), current_cover(), current_media(), current_session() (+19 more)

### Community 57 - "DockTokens"
Cohesion: 0.08
Nodes (26): DockItem, App, Clock, Divider, RecycleBin, Search, ShowDesktop, Start (+18 more)

### Community 58 - "shell.rs"
Cohesion: 0.06
Nodes (33): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), Boot, compose(), ANIM_BOUNCE (+25 more)

### Community 59 - "PlatformResult"
Cohesion: 0.14
Nodes (15): IconSource, PlatformResult, SystemAudio, access(), describe(), listener(), notification_access(), NotificationAccess (+7 more)

### Community 60 - "drop_target.rs"
Cohesion: 0.06
Nodes (13): APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), DropInput, Drop, Leave, Over, DropTarget (+5 more)

### Community 61 - "catalog.rs"
Cohesion: 0.11
Nodes (13): AppCatalog, build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw() (+5 more)

### Community 62 - "probe.rs"
Cohesion: 0.10
Nodes (15): Degraded, capabilities(), Unavailable, BACKDROP_MIN_BUILD, battery_flags(), battery_from_flag(), battery_level(), network_list_responds() (+7 more)

### Community 63 - "PlatformEvent"
Cohesion: 0.14
Nodes (14): PlatformEvent, ClockTick, DpiChanged, ExplorerRestarted, ForegroundChanged, MonitorsChanged, PowerResumed, RecycleBinChanged (+6 more)

### Community 64 - "Análise competitiva: Doca"
Cohesion: 0.08
Nodes (26): 10.1 Anatomia e estados da Ilha, 10.2 Fontes de dados no WinMcDock e classificação, 10.3 Custo medido do Doca, 10.4 Proposta: HUD de volume do WinMcDock (0.1.0 se couber), 10.5 A Ilha para o WinMcDock: notas de backlog, 10.6 Não observado, 10. Ilha, mídia e volume, 1. O que o Doca é (+18 more)

### Community 65 - "WindowId"
Cohesion: 0.15
Nodes (10): app_windows(), ComApartment, existing(), hwnd_of(), integration_own_window_lifecycle(), show_async(), TestWindow, wait_until() (+2 more)

### Community 66 - "autostart.rs"
Cohesion: 0.12
Nodes (9): Autostart, builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME (+1 more)

### Community 67 - "dock_painter.rs"
Cohesion: 0.11
Nodes (6): DockPainter, ICON_SIZES_PER_APP, IconEntry, scaled_icon(), color(), vgrad()

### Community 68 - "view.rs"
Cohesion: 0.10
Nodes (31): app_item(), bgra_premul_to_rgba(), context_menu_model(), EXPLORER_AUMID, frame_bounds(), frame_sits_on_the_work_area_bottom(), HUD_FADE, hud_opacity() (+23 more)

### Community 69 - "appbar.rs"
Cohesion: 0.05
Nodes (28): DisplayProvider, MonitorId, MonitorInfo, PhysicalRect, AppBar, appbar_data(), AppBarNotice, FullScreen (+20 more)

### Community 70 - "taskbar.rs"
Cohesion: 0.05
Nodes (51): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), rotates_by_size_and_keeps_three(), RotatingFile (+43 more)

### Community 71 - "PlatformThread"
Cohesion: 0.17
Nodes (11): ActionSink, Context, install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread, run() (+3 more)

### Community 72 - "text.rs"
Cohesion: 0.16
Nodes (8): CACHE_LIMIT, FontKind, Symbols, Text, Fonts, Glyph, size_key(), ellipsize()

### Community 73 - "DockWindow"
Cohesion: 0.12
Nodes (15): SurfaceInput, DpiChanged, Leave, Move, Press, Release, Wheel, DockWindow (+7 more)

### Community 74 - "updater.rs"
Cohesion: 0.05
Nodes (11): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS, SEND_TIMEOUT_MS, sha256_matches_known_vectors_across_chunks() (+3 more)

### Community 75 - "Ctx"
Cohesion: 0.24
Nodes (3): Ctx, Slot, volume_bars()

### Community 76 - "ADR-015 Pipeline de icones (Native/Rounded/Glass), cache"
Cohesion: 0.14
Nodes (16): ADR-015 Pipeline de icones (Native/Rounded/Glass), cache, Estilos de icone Native, Rounded, Glass, Estados da Dock (hover, pressed, running, attention...), PoC-05 Icones em alta resolucao (Shell), PoC-06 Identidade de app e agrupamento, PoC-07 Foco e regras de foreground, PoC-11 Notificacoes e badges de terceiros, SetForegroundWindow e tensao com WS_EX_NOACTIVATE (+8 more)

### Community 77 - ".card_content"
Cohesion: 0.25
Nodes (7): draw_symbol(), rrect(), solid(), Ctx, fade(), Layout, Rect

### Community 78 - "doc/README.md (indice da documentacao)"
Cohesion: 0.14
Nodes (13): DESIGN.md (design system), Identidade da marca pixel art (simbolo da Dock), Paleta e tokens semanticos (Brand Blue 0088F5), Temas Dark Glass, Light, System, Adaptive Glass, Tokens de design em DIP (preliminares), Matriz de compatibilidade Windows/X11/Wayland, Regressao visual com baseline aprovada, doc/README.md (indice da documentacao) (+5 more)

### Community 80 - "translate"
Cohesion: 0.24
Nodes (10): dpi_comes_from_low_word(), dpi_from_wparam(), lp(), lparam_point(), lparam_point_is_signed(), shared_of(), translate(), wheel_delta() (+2 more)

### Community 81 - "Item"
Cohesion: 0.13
Nodes (15): build_menu(), Item, About, Autostart, CheckUpdates, Header, OpenSettings, Quit (+7 more)

### Community 82 - "update.rs"
Cohesion: 0.12
Nodes (31): ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix(), EXE_ASSET (+23 more)

### Community 83 - "Modulo platform (PAL, traits e Capabilities)"
Cohesion: 0.17
Nodes (10): Convencoes de codigo Rust (rustfmt, clippy, sem unwrap, SAFETY), Quality gates planejados (fmt, clippy, test, build --locked, cargo deny), Adapter platform/linux (Fase 7), Adapter platform/windows (unsafe e FFI isolados), Capabilities: Suportado, Degradado, Indisponivel, Modulo platform (PAL, traits e Capabilities), Dock unificada: apps, indicadores, controles, relogio no mesmo container, Problema: limitacoes da barra de tarefas do Windows (+2 more)

### Community 84 - "island.rs"
Cohesion: 0.15
Nodes (8): ANIM_FRAME, DWELL, EQ_FRAME, LEAVE_DELAY, load_fonts(), MORPH, TICK, IslandFonts

### Community 85 - "on_tray_message"
Cohesion: 0.19
Nodes (10): delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), MenuEntry, on_tray_message(), remove_tray_icon_on_crash(), show_context_menu(), show_menu() (+2 more)

### Community 86 - "os_error"
Cohesion: 0.07
Nodes (7): BgraFrame, DockSurface, Surface, IslandWindow, register_class(), Surface, last_os_error()

### Community 87 - "island_painter.rs"
Cohesion: 0.06
Nodes (31): PainterError, InvalidTextFont, app_label(), BUTTONS, c(), format_time(), frame_size(), hit_test() (+23 more)

### Community 88 - "ADR-008 Material de vidro via DWM documentado + fallback"
Cohesion: 0.25
Nodes (11): ADR-008 Material de vidro via DWM documentado + fallback, ADR-009 Coexistencia com a barra nativa, Material de vidro e fallback translucido, DWMWA_SYSTEMBACKDROP_TYPE (Windows 11 build 22621), APIs proibidas como caminho principal, PoC-04 Blur real com janela transparente do Slint, PoC-12 Ocultar barra nativa de forma reversivel, RF-016 Gerenciamento da barra original do Windows (+3 more)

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

### Community 94 - "RF-017 Persistencia local"
Cohesion: 0.29
Nodes (7): ADR-005 Persistencia JSON versionado, gravacao atomica, RF-009 Drag and drop, RF-014 Inicializacao com o Windows, RF-017 Persistencia local, RNF-013 Testabilidade sem Windows real, RNF-016 Recuperacao apos falhas, Estrategia de testes por nivel

### Community 95 - "tile.rs"
Cohesion: 0.14
Nodes (24): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+16 more)

### Community 96 - "ADR-004 Camada platform/ com Capabilities"
Cohesion: 0.40
Nodes (6): ADR-004 Camada platform/ com Capabilities, Capabilities e fallbacks (Suportado/Degradado/Indisponivel), RF-022 Capacidades de plataforma e fallback, Checklist de code review, STACK.md (stack e licencas), Tecnologias aprovadas (Rust, serde, tracing, windows-rs)

### Community 97 - "RgbaImage"
Cohesion: 0.12
Nodes (9): RgbaImage, decode(), encode(), Entry, IconCache, IconKey, Reader, Reader<'a> (+1 more)

### Community 98 - "duration"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 99 - "UpdateError"
Cohesion: 0.10
Nodes (22): parse_release(), release_json_parses_with_unknown_fields(), UpdateError, BadReleaseJson, ChecksumMismatch, HttpStatus, Io, MissingAsset (+14 more)

### Community 100 - "Marco 0.1.0 (Windows x64, Fases 1 a 3)"
Cohesion: 0.67
Nodes (3): Marco 0.1.0 (Windows x64, Fases 1 a 3), Roadmap de fases 0 a 7, Recomendacoes para a v0.1.0

### Community 101 - "MenuAction"
Cohesion: 0.21
Nodes (14): AppMenuFacts, context_menu(), MenuAction, Close, DockOptions, EmptyRecycleBin, Launch, Minimize (+6 more)

### Community 102 - "AppId"
Cohesion: 0.11
Nodes (9): AppId, PinnedApp, RunningApp, String, WindowInfo, AppItem, AudioState, DockState (+1 more)

### Community 103 - "recycle_bin.rs"
Cohesion: 0.04
Nodes (27): AppLauncher, DesktopToggle, PlatformError, Denied, Io, NotFound, Os, manual_toggle_desktop_once() (+19 more)

### Community 104 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 105 - ".open"
Cohesion: 0.11
Nodes (19): apply_language(), CatalogApp, ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks, fold() (+11 more)

### Community 106 - "cache.rs"
Cohesion: 0.20
Nodes (16): disk_roundtrip_and_stamp_invalidation(), EXT, get(), hash_is_stable_and_key_sensitive(), img(), key(), lru_evicts_by_byte_limit(), MAGIC (+8 more)

### Community 107 - "Symbol"
Cohesion: 0.15
Nodes (12): Symbol, Battery, Language, Microphone, Muted, Network, Search, Start (+4 more)

### Community 108 - "diff"
Cohesion: 0.53
Nodes (6): Change, Changed, Created, Destroyed, None, diff()

### Community 109 - "mic.rs"
Cohesion: 0.29
Nodes (7): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), MicActivity, MicApp, name_prefers_session_then_stem()

### Community 110 - "download_verified"
Cohesion: 0.25
Nodes (9): expected_sha256(), parse_hex32(), sums_accept_text_and_binary_mode_and_any_case(), sums_refuse_missing_malformed_and_duplicate_lines(), ChecksumMissing, download_verified(), ensure_writable(), remove_if_exists() (+1 more)

### Community 111 - "shell_keys.rs"
Cohesion: 0.14
Nodes (8): chord(), chords_press_in_order_and_release_in_reverse(), decoded(), open(), ShellSurface, Search, Start, TaskView

### Community 112 - "dock_painter/tests.rs"
Cohesion: 0.26
Nodes (17): all_supported(), crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon(), light_and_dark_differ(), over_wallpaper() (+9 more)

### Community 113 - "icons/mod.rs"
Cohesion: 0.21
Nodes (12): DEFAULT_MEMORY_LIMIT_BYTES, add_hairline(), filled_tile(), axis_weights(), PremulImage, red_edge_has_no_dark_halo(), resize(), roundtrip_premul_is_stable() (+4 more)

### Community 114 - "old_path"
Cohesion: 0.28
Nodes (14): cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back(), roll_back(), running_exe_can_be_swapped_and_rolled_back(), sibling() (+6 more)

### Community 115 - "TrayAction"
Cohesion: 0.25
Nodes (8): spawn_platform_thread(), TrayAction, Command, ContextMenuPick, SetAutostart, ShowAbout, ToggleTheme, own_pid()

### Community 116 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 117 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 118 - "duration"
Cohesion: 0.43
Nodes (4): debug_hides_text(), position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 119 - "PointerButton"
Cohesion: 0.50
Nodes (4): PointerButton, Left, Middle, Right

### Community 120 - "Capabilities"
Cohesion: 0.33
Nodes (4): Capabilities, CapabilityLevel, Supported, Unavailable

### Community 122 - "dev-live.ps1"
Cohesion: 0.60
Nodes (3): Invoke-Build(), Restart-Dock(), Write-Step()

### Community 123 - "TileTheme"
Cohesion: 0.67
Nodes (3): TileTheme, Dark, Light

## Knowledge Gaps
- **291 isolated node(s):** `AppUserModelId`, `Executable`, `Shortcut`, `Io`, `Serialize` (+286 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 796 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PlatformResult` connect `PlatformResult` to `LaunchTarget`, `instance.rs`, `tray.rs`, `icons.rs`, `events.rs`, `audio.rs`, `window_manager.rs`, `dock_window.rs`, `WindowId`, `media.rs`, `drop_target.rs`, `catalog.rs`, `WindowId`, `autostart.rs`, `appbar.rs`, `taskbar.rs`, `PlatformThread`, `DockWindow`, `Item`, `on_tray_message`, `os_error`, `recycle_bin.rs`, `shell_keys.rs`, `TrayAction`?**
  _High betweenness centrality (0.111) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `App` (e.g. with `Capabilities` and `VolumeWatch`) actually correct?**
  _`App` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `AppUserModelId`, `Executable`, `Shortcut` to the rest of the system?**
  _291 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Design System and Brand` be split into smaller, more focused modules?**
  _Cohesion score 0.14492753623188406 - nodes in this community are weakly interconnected._
- **Why does `RgbaImage` connect `RgbaImage` to `LaunchTarget`, `dock_painter.rs`, `AppId`, `recycle_bin.rs`, `.open`, `cache.rs`, `dock_painter/tests.rs`, `icons/mod.rs`, `normalize.rs`, `island.rs`, `icons.rs`, `Island`, `island_painter.rs`, `media.rs`, `DockTokens`, `shell.rs`, `PlatformResult`, `tile.rs`?**
  _High betweenness centrality (0.081) - this node is a cross-community bridge._
- **Should `Referencias visuais do mantenedor (assets, alta fidelidade, inspiracao)` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._
- **Why does `AppId` connect `AppId` to `dock.rs`, `LaunchTarget`, `app.rs`, `store.rs`, `mapping.rs`, `render_test.rs`, `icons.rs`, `events.rs`, `window_manager.rs`, `DockTokens`, `shell.rs`, `PlatformResult`, `drop_target.rs`, `catalog.rs`, `dock_painter.rs`, `view.rs`, `Ctx`, `Command`, `MenuAction`, `.open`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._