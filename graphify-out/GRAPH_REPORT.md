# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 175 files · ~205,459 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 1425 nodes · 3110 edges · 62 communities (45 shown, 17 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 138 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `46e01b29`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- audio_devices.rs
- dock.rs
- display.rs
- [Não publicado][Não publicado]
- wifi.rs
- shell_keys.rs
- shell/mod.rs
- magnify.rs
- input_lang.rs
- .interfaces
- render_test.rs
- tests.rs
- island.rs
- tray_panel_painter.rs
- tray_panel.rs
- windows/primary_bar.rs
- icons.rs
- application/primary_bar.rs
- App
- Host
- Island
- .refresh
- .configure
- shell/tray_panel.rs
- ShellSurface
- application/preview.rs
- Ev
- tray_panel_window.rs
- Ctx
- PrimaryBar
- MeterWorker
- FlyoutAnchor
- bluetooth.rs
- WifiNetwork
- run
- super
- Requisitos funcionais
- preview_painter.rs
- Decisões de Arquitetura (ADR) — WinMcDock
- probe.rs
- TrayPanelWindow
- CLAUDE.md — WinMcDock
- HoverAction
- IPolicyConfig
- Capabilities
- send
- windows/mod.rs
- core/mod.rs
- PanelInput
- os_err
- Client
- same_cards
- system.rs
- PCWSTR
- Integração com a Plataforma — WinMcDock
- PanelKey
- DeviceWatch
- winmcdock
- DESIGN.md — WinMcDock

## God Nodes (most connected - your core abstractions)
1. `App` - 48 edges
2. `Island` - 46 edges
3. `Requisitos funcionais` - 29 edges
4. `Preview` - 27 edges
5. `Magnifier` - 24 edges
6. `Decisões de Arquitetura (ADR) — WinMcDock` - 24 edges
7. `App` - 23 edges
8. `DESIGN.md — WinMcDock` - 20 edges
9. `CLAUDE.md — WinMcDock` - 19 edges
10. `with_app()` - 18 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `TrayPanels`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/shell/tray_panel.rs
- `TrayPanels` --references--> `DeviceWatch`  [INFERRED]
  desktop/src/application/shell/tray_panel.rs → desktop/src/platform/windows/audio_devices.rs
- `TrayPanels` --references--> `WifiWatch`  [INFERRED]
  desktop/src/application/shell/tray_panel.rs → desktop/src/platform/windows/wifi.rs
- `App` --references--> `Capabilities`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/core/capabilities.rs
- `App` --references--> `MultiDock`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/multi_dock.rs

## Import Cycles
- 1-file cycle: `desktop/src/platform/windows/audio_devices.rs -> desktop/src/platform/windows/audio_devices.rs`
- 1-file cycle: `desktop/src/platform/windows/display.rs -> desktop/src/platform/windows/display.rs`
- 1-file cycle: `desktop/src/application/shell/system.rs -> desktop/src/application/shell/system.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/icons.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons.rs`

## Communities (62 total, 17 thin omitted)

### Community 0 - "audio_devices.rs"
Cohesion: 0.09
Nodes (5): CLSID_POLICY_CONFIG_CLIENT, device_id(), DeviceClient, friendly_name(), PKEY_DEVICE_FRIENDLY_NAME

### Community 2 - "display.rs"
Cohesion: 0.06
Nodes (30): covered_monitor(), full_screen_is_per_monitor_and_sticky(), full_screen_step(), mon(), only_a_window_covering_the_whole_monitor_is_full_screen(), perf_sample(), pick(), picks_choice_then_primary_then_first() (+22 more)

### Community 3 - "[Não publicado][Não publicado]"
Cohesion: 0.29
Nodes (6): Adicionado, Alterado, Changelog — WinMcDock, Corrigido, [Não publicado][Não publicado], Removido

### Community 6 - "shell/mod.rs"
Cohesion: 0.08
Nodes (11): ANIM_DRAG, ANIM_MAGNIFY, App, FRAME_INTERVAL, load_fonts(), run(), SAVE_DELAY, SHIFT_DURATION (+3 more)

### Community 7 - "magnify.rs"
Cohesion: 0.07
Nodes (31): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+23 more)

### Community 8 - "input_lang.rs"
Cohesion: 0.09
Nodes (12): current(), display_name(), languages(), layout_name(), lists_installed_languages(), LOCALE_NAME_MAX_LENGTH, LOCALE_SLOCALIZEDDISPLAYNAME, locale_tag() (+4 more)

### Community 9 - ".interfaces"
Cohesion: 0.32
Nodes (7): adapter_present(), connect(), lists_networks_read_only(), networks(), scan(), watch(), wlan_err()

### Community 10 - "render_test.rs"
Cohesion: 0.10
Nodes (3): dock_preview(), Headless, render_pages_headless()

### Community 11 - "tests.rs"
Cohesion: 0.14
Nodes (24): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon() (+16 more)

### Community 12 - "island.rs"
Cohesion: 0.07
Nodes (16): ANIM_FRAME, DWELL, either_full_screen_source_hides_the_island(), EQ_FRAME, LEAVE_DELAY, load_fonts(), MIC_SHOW, MORPH (+8 more)

### Community 13 - "tray_panel_painter.rs"
Cohesion: 0.07
Nodes (28): devices(), fit_text(), hit_test(), hit_test_maps_rows_and_volume_regions(), ICON_BLUETOOTH, ICON_CHECK, ICON_ETHERNET, ICON_GLOBE (+20 more)

### Community 14 - "tray_panel.rs"
Cohesion: 0.11
Nodes (32): apply_device_change(), bars_cover_the_range(), close_decisions(), default_move_follows_windows_not_the_click(), dev(), device_reducer_lists_sorted_and_reports_change(), device_reducer_moves_default_and_ignores_unknown(), DeviceChange (+24 more)

### Community 15 - "windows/primary_bar.rs"
Cohesion: 0.08
Nodes (5): SETTLE_TIMER, SETTLE_TIMER_MS, WM_EXPLORER_RESTARTED, WM_SET_EXTRAS, WM_SET_HEIGHT

### Community 16 - "icons.rs"
Cohesion: 0.10
Nodes (4): App, file_stamp(), IconJob, spawn_icon_worker()

### Community 17 - "application/primary_bar.rs"
Cohesion: 0.14
Nodes (12): anchor(), anchor_in(), apply(), each_monitor_anchors_to_its_own_strip(), off_paths_without_a_running_bar_are_noops(), prepare(), rect(), restore_cli() (+4 more)

### Community 18 - "App"
Cohesion: 0.06
Nodes (16): App, App, background(), log_err(), post(), quit_loop(), stop_platform(), App (+8 more)

### Community 19 - "Host"
Cohesion: 0.19
Nodes (9): Extra, Host, PrimaryBarEvent, Extras, Failed, FullScreen, Reserved, with_host() (+1 more)

### Community 21 - ".refresh"
Cohesion: 0.22
Nodes (3): poll_notices(), set_full_screen(), with_island()

### Community 22 - ".configure"
Cohesion: 0.23
Nodes (6): apply(), ask_notification_access(), background(), post(), start_mic_watch(), start_watch()

### Community 23 - "shell/tray_panel.rs"
Cohesion: 0.08
Nodes (40): OpenPanel, TrayPanels, InputLanguage, NetworkStatus, bottom_margin_px(), device_icon(), frame_size(), langs() (+32 more)

### Community 24 - "ShellSurface"
Cohesion: 0.18
Nodes (13): open(), open_flyout(), open_flyout_at(), opens_the_tray_flyout(), reveal_hidden_taskbar(), ShellSurface, InputSwitcher, QuickSettings (+5 more)

### Community 25 - "application/preview.rs"
Cohesion: 0.12
Nodes (13): background(), dismiss(), FADE_FRAME, hover(), post(), Preview, Shown, Target (+5 more)

### Community 26 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 28 - "Ctx"
Cohesion: 0.38
Nodes (3): c(), Ctx, PanelPalette

### Community 31 - "FlyoutAnchor"
Cohesion: 0.32
Nodes (6): class_of(), flyout_event(), FlyoutAnchor, place(), Watch, watch_flyout()

### Community 32 - "bluetooth.rs"
Cohesion: 0.27
Nodes (7): find(), radio_on(), RadioType, Bluetooth, WiFi, reads_radios_read_only(), set_radio()

### Community 33 - "WifiNetwork"
Cohesion: 0.29
Nodes (6): WifiNetwork, network(), WifiList, Denied, Networks, NoAdapter

### Community 35 - "super"
Cohesion: 0.13
Nodes (7): Settings, LayoutPage, render_dock_sizes(), probe_reasons_are_all_translated(), reason_code(), REASON_OTHER, SystemPage

### Community 36 - "Requisitos funcionais"
Cohesion: 0.05
Nodes (38): Backlog priorizado para a primeira implementação desktop (Fase 1), Fluxos principais, Fora de escopo e backlog, Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026), Personas, PRD — WinMcDock, Requisitos funcionais, Requisitos não funcionais (+30 more)

### Community 38 - "preview_painter.rs"
Cohesion: 0.06
Nodes (49): baseline(), c(), CardRects, compact_cards_stack_with_icon_left_and_no_thumbnail_box(), cross(), DARK, disc_icon(), draw_icon() (+41 more)

### Community 39 - "Decisões de Arquitetura (ADR) — WinMcDock"
Cohesion: 0.08
Nodes (24): ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime, ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`), ADR-003 — Slint como framework de UI e licença do Slint, ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`, ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco, ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local, ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência, ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal (+16 more)

### Community 40 - "probe.rs"
Cohesion: 0.09
Nodes (7): BACKDROP_MIN_BUILD, NO_BATTERY, parse_build(), parses_build_number(), real_probe(), UNKNOWN_BATTERY, windows_build()

### Community 41 - "TrayPanelWindow"
Cohesion: 0.14
Nodes (5): manual_present_key_and_hide(), pump_for(), register_class(), Surface, TrayPanelWindow

### Community 42 - "CLAUDE.md — WinMcDock"
Cohesion: 0.11
Nodes (19): 10. Design system, 11. Segurança e privacidade, 12. Dependências, 13. Fluxo de trabalho, 14. Registro de decisões, 15. Orquestração de agentes, 16. Política de alterações na documentação, 17. Nunca faça (guardrails) (+11 more)

### Community 43 - "HoverAction"
Cohesion: 0.10
Nodes (22): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+14 more)

### Community 45 - "Capabilities"
Cohesion: 0.24
Nodes (10): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, battery_flags(), battery_from_flag(), battery_level() (+2 more)

### Community 46 - "send"
Cohesion: 0.43
Nodes (4): chord(), chords_press_in_order_and_release_in_reverse(), decoded(), send()

### Community 49 - "PanelInput"
Cohesion: 0.17
Nodes (12): PanelInput, CaptureLost, Deactivated, Key, Leave, Move, Press, Release (+4 more)

### Community 50 - "os_err"
Cohesion: 0.38
Nodes (10): enumerator(), lists_outputs_read_only(), output_devices(), policy_config(), set_default_output(), switch_available(), watch_devices(), ensure_com() (+2 more)

### Community 51 - "Client"
Cohesion: 0.33
Nodes (3): Client, Sink, WifiWatch

### Community 52 - "same_cards"
Cohesion: 0.67
Nodes (3): same_cards(), same_cards_ignores_titles_only(), win()

### Community 53 - "system.rs"
Cohesion: 0.12
Nodes (4): ANIM_HUD, Hud, open_system_surface(), tray_chevron()

### Community 56 - "Integração com a Plataforma — WinMcDock"
Cohesion: 0.22
Nodes (9): 1. Matriz de compatibilidade, 2. Capabilities e fallbacks, 3. APIs Windows candidatas, 4. Tecnologias Linux candidatas, 5. Não usar como caminho principal, 6.1 Resultados das PoCs executadas (17/dez/2026), 6. Provas de conceito (PoC-01..PoC-20), Fontes (+1 more)

### Community 59 - "PanelKey"
Cohesion: 0.29
Nodes (7): PanelKey, Activate, Down, Escape, Left, Right, Up

### Community 78 - "DESIGN.md — WinMcDock"
Cohesion: 0.08
Nodes (26): 10. Temas, 11. Tipografia, 12. Acessibilidade, 13. Identidade da marca, 14. Paleta e tokens semânticos, 15. Control Center e componentes, 16. Nunca faça, 17. Ilha (+18 more)

## Knowledge Gaps
- **67 isolated node(s):** `Listed`, `Language`, `Network`, `Volume`, `None` (+62 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 496 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `shell/mod.rs` to `dock.rs`, `magnify.rs`, `render_test.rs`, `Capabilities`, `icons.rs`, `core/mod.rs`, `App`, `system.rs`, `shell/tray_panel.rs`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `App` (e.g. with `MultiDock` and `TrayPanels`) actually correct?**
  _`App` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Listed`, `Language`, `Network` to the rest of the system?**
  _67 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `audio_devices.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08923076923076922 - nodes in this community are weakly interconnected._
- **Why does `Island` connect `Island` to `super`, `island.rs`, `.refresh`, `.configure`, `application/preview.rs`, `Ev`, `MeterWorker`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Should `dock.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11067193675889328 - nodes in this community are weakly interconnected._
- **Why does `ShellSurface` connect `ShellSurface` to `shell_keys.rs`, `shell/mod.rs`, `send`, `App`, `system.rs`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._