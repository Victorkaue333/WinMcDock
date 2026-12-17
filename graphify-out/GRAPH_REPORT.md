# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 175 files · ~205,641 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 3595 nodes · 8924 edges · 139 communities (123 shown, 16 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 488 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dd3f1e20`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- os_err
- launcher/mod.rs
- display/mod.rs
- [Não publicado][Não publicado]
- wifi/mod.rs
- shell_keys.rs
- shell/mod.rs
- multi_dock/mod.rs
- input_lang/mod.rs
- dock_window/mod.rs
- render_test.rs
- tests.rs
- application/preview/mod.rs
- tray_panel_painter/mod.rs
- windows/media/mod.rs
- tray/mod.rs
- windows/icons/mod.rs
- application/primary_bar/mod.rs
- App
- core/dock/mod.rs
- windows/mic/mod.rs
- view/mod.rs
- appbar/mod.rs
- taskbar/mod.rs
- window_manager/mod.rs
- events/mod.rs
- last_os_error
- tray_panel_window/mod.rs
- live/mod.rs
- instance/mod.rs
- application/island/mod.rs
- launch/mod.rs
- PlatformError
- recycle_bin/mod.rs
- logging/mod.rs
- super
- Requisitos funcionais
- island_painter/mod.rs
- Decisões de Arquitetura (ADR) — WinMcDock
- audio_devices/mod.rs
- windows/updater/mod.rs
- CLAUDE.md — WinMcDock
- store/mod.rs
- IPolicyConfig
- Island
- presentation/control_center/mod.rs
- windows/mod.rs
- AppId
- normalize/mod.rs
- wndproc
- PreviewWindow
- .after_start
- dock_painter/mod.rs
- BgraFrame
- Rgba
- Integração com a Plataforma — WinMcDock
- notifications/mod.rs
- Settings
- update/mod.rs
- UpdateError
- Command
- PinnedApp
- App
- winmcdock
- .command
- tile/mod.rs
- drop_target/mod.rs
- preview_painter/mod.rs
- core/tray_panel/mod.rs
- catalog/mod.rs
- cache/mod.rs
- PCWSTR
- shell/tray_panel/mod.rs
- run
- taskbar_pins/mod.rs
- Row
- DESIGN.md — WinMcDock
- ARCHITECTURE — WinMcDock
- process_stats/mod.rs
- Preview
- MenuAction
- solid
- items/mod.rs
- IslandButton
- old_path
- WindowId
- PremulImage
- DropInput
- application/monitors/mod.rs
- tokens/mod.rs
- DockItem
- IconKey
- HoverAction
- paint
- AnimationClock
- Theme
- on_tray_message
- DockTokens
- Ev
- PreviewHit
- Version
- panic/mod.rs
- rc
- pages/windows/mod.rs
- pages/animations/mod.rs
- RgbaImage
- Ctx
- Notice
- paths/mod.rs
- App
- core/mic/mod.rs
- window_info
- Item
- .on_platform
- desktop/mod.rs
- .DragEnter
- pages/layout/mod.rs
- pages/system/mod.rs
- OpenTarget
- LevelBars
- TrayMenuState
- RowKind
- Target
- schema/control_center/mod.rs
- TrayAction
- Tray
- Layout
- diff
- 10. Fluxos principais
- behavior/mod.rs
- DockFonts
- Phase
- 8. Contratos internos e fluxo de eventos
- 4. Tokens

## God Nodes (most connected - your core abstractions)
1. `RgbaImage` - 77 edges
2. `AppId` - 73 edges
3. `Rgba` - 61 edges
4. `App` - 55 edges
5. `PinnedApp` - 49 edges
6. `WindowId` - 48 edges
7. `Island` - 46 edges
8. `os_err()` - 46 edges
9. `Command` - 43 edges
10. `DockState` - 43 edges

## Surprising Connections (you probably didn't know these)
- `start_mic_watch()` --calls--> `watch_mic()`  [INFERRED]
  desktop/src/application/island/mod.rs → desktop/src/platform/windows/mic/mod.rs
- `full_screen_step()` --calls--> `probe()`  [INFERRED]
  desktop/src/application/monitors/mod.rs → desktop/src/platform/windows/probe/mod.rs
- `App` --references--> `MultiDock`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/multi_dock/mod.rs
- `anchor_in()` --references--> `Item`  [INFERRED]
  desktop/src/application/primary_bar/mod.rs → desktop/src/platform/windows/tray/mod.rs
- `Drag` --references--> `DragTarget`  [INFERRED]
  desktop/src/application/shell/drag/mod.rs → desktop/src/core/drag/mod.rs

## Import Cycles
- 1-file cycle: `desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/system/mod.rs`
- 1-file cycle: `desktop/src/platform/windows/audio_devices/mod.rs -> desktop/src/platform/windows/audio_devices/mod.rs`
- 2-file cycle: `desktop/src/application/shell/drag/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/core/command/mod.rs -> desktop/src/core/dock/mod.rs -> desktop/src/core/command/mod.rs`
- 2-file cycle: `desktop/src/application/shell/icons/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons/mod.rs`
- 2-file cycle: `desktop/src/icons/normalize/mod.rs -> desktop/src/icons/tile/mod.rs -> desktop/src/icons/normalize/mod.rs`

## Communities (139 total, 16 thin omitted)

### Community 0 - "os_err"
Cohesion: 0.10
Nodes (12): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+4 more)

### Community 1 - "launcher/mod.rs"
Cohesion: 0.16
Nodes (12): open(), open_system_surface(), activate_aumid(), integration_launch_paths(), join_args(), launch_error(), launch_errors_are_typed(), quote_arg() (+4 more)

### Community 2 - "display/mod.rs"
Cohesion: 0.08
Nodes (19): rows(), collect_monitor(), DEFAULT_DPI, foreground_probe(), from_wide(), handles(), id_is_stable_and_ignores_padding(), monitor_id() (+11 more)

### Community 3 - "[Não publicado][Não publicado]"
Cohesion: 0.33
Nodes (6): Adicionado, Alterado, Changelog — WinMcDock, Corrigido, [Não publicado][Não publicado], Removido

### Community 4 - "wifi/mod.rs"
Cohesion: 0.07
Nodes (18): adapter_present(), Client, CLIENT_VERSION, connect(), connected(), lists_networks_read_only(), network(), networks() (+10 more)

### Community 5 - "shell_keys.rs"
Cohesion: 0.04
Nodes (25): chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), class_of(), decoded(), flyout_event(), FlyoutAnchor, open() (+17 more)

### Community 6 - "shell/mod.rs"
Cohesion: 0.06
Nodes (27): Drag, file_stamp(), IconJob, spawn_icon_worker(), ANIM_BOUNCE, ANIM_DRAG, ANIM_HUD, ANIM_MAGNIFY (+19 more)

### Community 7 - "multi_dock/mod.rs"
Cohesion: 0.05
Nodes (54): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+46 more)

### Community 8 - "input_lang/mod.rs"
Cohesion: 0.12
Nodes (12): current(), display_name(), languages(), layout_name(), lists_installed_languages(), LOCALE_NAME_MAX_LENGTH, LOCALE_SLOCALIZEDDISPLAYNAME, locale_tag() (+4 more)

### Community 9 - "dock_window/mod.rs"
Cohesion: 0.06
Nodes (26): APP_ICON_ID, bounds_must_match_frame(), CLASS, CLASS_NAME, DEFAULT_DPI, DockWindow, dpi_comes_from_low_word(), dpi_from_wparam() (+18 more)

### Community 10 - "render_test.rs"
Cohesion: 0.15
Nodes (3): dock_preview(), Headless, render_pages_headless()

### Community 11 - "tests.rs"
Cohesion: 0.05
Nodes (49): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err() (+41 more)

### Community 12 - "application/preview/mod.rs"
Cohesion: 0.15
Nodes (10): FADE_FRAME, Shown, thumb_rects(), FADE, fade_alpha(), FADE_OUT, fade_rises_in_and_falls_out(), MAX_CARDS (+2 more)

### Community 13 - "tray_panel_painter/mod.rs"
Cohesion: 0.08
Nodes (33): c(), device_icon(), devices(), hit_test_maps_rows_and_volume_regions(), ICON_BLUETOOTH, ICON_CHECK, ICON_ETHERNET, ICON_GLOBE (+25 more)

### Community 14 - "windows/media/mod.rs"
Cohesion: 0.08
Nodes (32): send_command(), debug_hides_text(), MediaSnapshot, position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap(), bind(), Bound (+24 more)

### Community 15 - "tray/mod.rs"
Cohesion: 0.04
Nodes (15): ICON_HWND, ICON_RESOURCE_ID, ICON_UID, MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER, MENU_HIDE_DOCK (+7 more)

### Community 16 - "windows/icons/mod.rs"
Cohesion: 0.05
Nodes (25): alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract(), hicon_to_rgba() (+17 more)

### Community 17 - "application/primary_bar/mod.rs"
Cohesion: 0.18
Nodes (10): anchor(), anchor_in(), apply(), each_monitor_anchors_to_its_own_strip(), off_paths_without_a_running_bar_are_noops(), prepare(), rect(), restore_cli() (+2 more)

### Community 18 - "App"
Cohesion: 0.16
Nodes (10): background(), log_err(), post(), stop_platform(), App, open_uri(), App, try_or_fallback() (+2 more)

### Community 19 - "core/dock/mod.rs"
Cohesion: 0.10
Nodes (34): tooltip_text(), app(), app_names(), AudioState, SystemControl, DockState, duplicate_pins_are_dropped(), exe_pin() (+26 more)

### Community 20 - "windows/mic/mod.rs"
Cohesion: 0.07
Nodes (24): MicActivity, active_app(), cpu_time(), DeviceEvents, exe_description_from_version_resource(), file_description(), mic_activity_capability(), MicWatch (+16 more)

### Community 21 - "view/mod.rs"
Cohesion: 0.08
Nodes (45): app_item(), app_of(), bgra_premul_to_rgba(), blank_icon_falls_back_to_the_next_source(), blank_icons_are_detected(), context_menu_model(), default_pins(), default_pins_pick_by_identity_in_order() (+37 more)

### Community 22 - "appbar/mod.rs"
Cohesion: 0.08
Nodes (14): AppBar, appbar_data(), AppBarNotice, FullScreen, Moved, None, MAX_BARS, monitor_rect() (+6 more)

### Community 23 - "taskbar/mod.rs"
Cohesion: 0.11
Nodes (34): Active, ACTIVE, appbar_data(), appbar_state(), apply(), child_hide_and_wait(), format_state(), hide_native_taskbar() (+26 more)

### Community 24 - "window_manager/mod.rs"
Cohesion: 0.06
Nodes (19): app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), GetApplicationUserModelId() (+11 more)

### Community 25 - "events/mod.rs"
Cohesion: 0.07
Nodes (24): ACTIVATE_MESSAGE, diff_tracks_create_change_destroy(), drain_commands(), emit_action(), group_running_keeps_first_seen_order(), HOOK_RANGES, info(), integration_events_latency_and_clean_shutdown() (+16 more)

### Community 26 - "last_os_error"
Cohesion: 0.06
Nodes (25): manual_present_key_and_hide(), PanelInput, CaptureLost, Deactivated, Key, Leave, Move, Press (+17 more)

### Community 27 - "tray_panel_window/mod.rs"
Cohesion: 0.04
Nodes (11): CLASS, CLASS_NAME, SETTLE_TIMER, SETTLE_TIMER_MS, WM_EXPLORER_RESTARTED, WM_SET_EXTRAS, WM_SET_HEIGHT, CLASS (+3 more)

### Community 28 - "live/mod.rs"
Cohesion: 0.10
Nodes (26): monitor_target_roundtrips_and_falls_back(), Monitors, MonitorTarget, All, Monitor, Primary, ALL_MONITORS, connect() (+18 more)

### Community 29 - "instance/mod.rs"
Cohesion: 0.14
Nodes (6): acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 30 - "application/island/mod.rs"
Cohesion: 0.09
Nodes (17): ANIM_FRAME, apply(), DWELL, either_full_screen_source_hides_the_island(), EQ_FRAME, LEAVE_DELAY, MeterWorker, MIC_SHOW (+9 more)

### Community 31 - "launch/mod.rs"
Cohesion: 0.08
Nodes (28): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), ALL, amplitudes_follow_the_icon_size(), BOUNCE_PAUSE (+20 more)

### Community 32 - "PlatformError"
Cohesion: 0.23
Nodes (7): find(), radio_on(), RadioType, Bluetooth, WiFi, reads_radios_read_only(), set_radio()

### Community 33 - "recycle_bin/mod.rs"
Cohesion: 0.07
Nodes (8): empty(), icon(), is_full(), open(), reads_state_and_icons(), recycle(), Watch, os_error()

### Community 34 - "logging/mod.rs"
Cohesion: 0.13
Nodes (7): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), RotatingFile

### Community 35 - "super"
Cohesion: 0.09
Nodes (12): rgba_roundtrip_and_validation(), Icons, IconStyle, Native, Rounded, Indicators, Island, Magnification (+4 more)

### Community 36 - "Requisitos funcionais"
Cohesion: 0.05
Nodes (38): Backlog priorizado para a primeira implementação desktop (Fase 1), Fluxos principais, Fora de escopo e backlog, Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026), Personas, PRD — WinMcDock, Requisitos funcionais, Requisitos não funcionais (+30 more)

### Community 38 - "island_painter/mod.rs"
Cohesion: 0.08
Nodes (18): load_fonts(), app_label(), c(), format_time(), frame_size(), IslandFonts, IslandMetrics, IslandPainter (+10 more)

### Community 39 - "Decisões de Arquitetura (ADR) — WinMcDock"
Cohesion: 0.08
Nodes (24): ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime, ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`), ADR-003 — Slint como framework de UI e licença do Slint, ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`, ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco, ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local, ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência, ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal (+16 more)

### Community 40 - "audio_devices/mod.rs"
Cohesion: 0.11
Nodes (14): CLSID_POLICY_CONFIG_CLIENT, device_id(), DeviceClient, DeviceWatch, enumerator(), friendly_name(), lists_outputs_read_only(), output_devices() (+6 more)

### Community 41 - "windows/updater/mod.rs"
Cohesion: 0.06
Nodes (9): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS, SEND_TIMEOUT_MS, sha256_file() (+1 more)

### Community 42 - "CLAUDE.md — WinMcDock"
Cohesion: 0.11
Nodes (19): 10. Design system, 11. Segurança e privacidade, 12. Dependências, 13. Fluxo de trabalho, 14. Registro de decisões, 15. Orquestração de agentes, 16. Política de alterações na documentação, 17. Nunca faça (guardrails) (+11 more)

### Community 43 - "store/mod.rs"
Cohesion: 0.12
Nodes (27): BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults(), FILE_NAME, future_version_loads_known_fields_and_is_preserved_on_save(), load(), Loaded (+19 more)

### Community 44 - "IPolicyConfig"
Cohesion: 0.14
Nodes (3): DeviceClient_Impl, IPolicyConfig, set_default_endpoint()

### Community 45 - "Island"
Cohesion: 0.15
Nodes (8): background(), Island, poll_notices(), post(), set_full_screen(), start_mic_watch(), start_watch(), with_island()

### Community 46 - "presentation/control_center/mod.rs"
Cohesion: 0.10
Nodes (14): apply_language(), ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks, fold(), matches_query() (+6 more)

### Community 48 - "AppId"
Cohesion: 0.09
Nodes (21): windows_changed(), AppId, RunningApp, String, WindowInfo, PlatformEvent, ClockTick, DpiChanged (+13 more)

### Community 49 - "normalize/mod.rs"
Cohesion: 0.13
Nodes (34): alpha(), bbox(), bench_normalize_256_to_64(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles(), IconStyle, Native (+26 more)

### Community 50 - "wndproc"
Cohesion: 0.12
Nodes (14): callback_message(), create_window(), Extra, ExtraStrips, Host, PrimaryBar, PrimaryBarEvent, Extras (+6 more)

### Community 51 - "PreviewWindow"
Cohesion: 0.09
Nodes (12): class_of(), cpu_time(), live_thumbnail_in_layered_popup(), PreviewWindow, pump_for(), register_class(), Shared, Surface (+4 more)

### Community 52 - ".after_start"
Cohesion: 0.10
Nodes (8): App, App, App, App, quit_loop(), App, App, icon_style()

### Community 53 - "dock_painter/mod.rs"
Cohesion: 0.09
Nodes (8): Ctx, DockPainter, ICON_SIZES_PER_APP, IconEntry, resample(), scaled_icon(), vgrad(), volume_bars()

### Community 54 - "BgraFrame"
Cohesion: 0.08
Nodes (10): BgraFrame, IslandWindow, manual_level_bars_cost(), pump(), register_class(), Shared, Surface, translate() (+2 more)

### Community 55 - "Rgba"
Cohesion: 0.16
Nodes (26): Rgba, String, adapt(), alpha_for(), Backdrop, BLACK, brute(), c() (+18 more)

### Community 56 - "Integração com a Plataforma — WinMcDock"
Cohesion: 0.22
Nodes (9): 1. Matriz de compatibilidade, 2. Capabilities e fallbacks, 3. APIs Windows candidatas, 4. Tecnologias Linux candidatas, 5. Não usar como caminho principal, 6.1 Resultados das PoCs executadas (17/dez/2026), 6. Provas de conceito (PoC-01..PoC-20), Fontes (+1 more)

### Community 57 - "notifications/mod.rs"
Cohesion: 0.12
Nodes (21): ask_notification_access(), access(), ask_notification_access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch (+13 more)

### Community 58 - "Settings"
Cohesion: 0.09
Nodes (7): Settings, AppearancePage, GeneralPage, LANGUAGES, ICON_STYLES, IconsPage, MediaPage

### Community 59 - "update/mod.rs"
Cohesion: 0.12
Nodes (31): check(), ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix() (+23 more)

### Community 60 - "UpdateError"
Cohesion: 0.08
Nodes (29): install(), expected_sha256(), parse_hex32(), parse_release(), release_json_parses_with_unknown_fields(), sums_accept_text_and_binary_mode_and_any_case(), sums_refuse_missing_malformed_and_duplicate_lines(), UpdateError (+21 more)

### Community 61 - "Command"
Cohesion: 0.06
Nodes (32): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+24 more)

### Community 63 - "PinnedApp"
Cohesion: 0.12
Nodes (20): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), launched_by(), LaunchTarget, AppUserModelId, Executable, Shortcut, PinnedApp (+12 more)

### Community 64 - "App"
Cohesion: 0.12
Nodes (8): App, App, drag_started(), DRAG_THRESHOLD_PX, DragZones, insertion_and_unpin_thresholds(), insertion_index(), leaves_dock()

### Community 66 - ".command"
Cohesion: 0.14
Nodes (7): App, App, pin_for_running(), running_pins_keep_identity_and_pick_a_launchable_target(), wheel_cycles_an_apps_windows(), wheel_notches(), wheel_window()

### Community 67 - "tile/mod.rs"
Cohesion: 0.15
Nodes (23): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+15 more)

### Community 68 - "drop_target/mod.rs"
Cohesion: 0.10
Nodes (8): all_files(), APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), file_paths(), pinnable(), rejects_documents_folders_and_empty(), shell_items()

### Community 69 - "preview_painter/mod.rs"
Cohesion: 0.11
Nodes (26): c(), compact_cards_stack_with_icon_left_and_no_thumbnail_box(), DARK, disc_icon(), DWELL, FALLBACK_SOURCE, fit(), fit_keeps_aspect_and_never_upscales() (+18 more)

### Community 70 - "core/tray_panel/mod.rs"
Cohesion: 0.14
Nodes (27): apply_device_change(), bars_cover_the_range(), default_move_follows_windows_not_the_click(), dev(), device_reducer_lists_sorted_and_reports_change(), device_reducer_moves_default_and_ignores_unknown(), DeviceChange, DefaultChanged (+19 more)

### Community 71 - "catalog/mod.rs"
Cohesion: 0.12
Nodes (11): build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw(), real_catalog() (+3 more)

### Community 72 - "cache/mod.rs"
Cohesion: 0.17
Nodes (19): DEFAULT_MEMORY_LIMIT_BYTES, disk_roundtrip_and_stamp_invalidation(), Entry, EXT, get(), hash_is_stable_and_key_sensitive(), img(), key() (+11 more)

### Community 74 - "shell/tray_panel/mod.rs"
Cohesion: 0.11
Nodes (14): only_the_three_segments_have_panels(), OpenPanel, panel_kind(), TrayPanels, close_decisions(), foreground_closes(), PanelKind, Language (+6 more)

### Community 75 - "run"
Cohesion: 0.17
Nodes (14): ActionSink, Context, create_window(), install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread (+6 more)

### Community 76 - "taskbar_pins/mod.rs"
Cohesion: 0.17
Nodes (14): is_file_path(), display_name(), exe_target(), exe_target_for(), exe_targets_by_aumid(), EXPLORER_AUMID, Link, link() (+6 more)

### Community 77 - "Row"
Cohesion: 0.15
Nodes (20): InputLanguage, frame_size(), hit_test(), langs(), language_rows(), language_rows_mark_current_and_end_with_link(), layout(), layout_puts_a_divider_before_links() (+12 more)

### Community 78 - "DESIGN.md — WinMcDock"
Cohesion: 0.09
Nodes (22): 10. Temas, 11. Tipografia, 12. Acessibilidade, 13. Identidade da marca, 14. Paleta e tokens semânticos, 15. Control Center e componentes, 16. Nunca faça, 17. Ilha (+14 more)

### Community 79 - "ARCHITECTURE — WinMcDock"
Cohesion: 0.09
Nodes (23): 11. Tratamento de erros e diagnóstico, 12. Outras decisões estruturais, 13. Riscos arquiteturais, 14. Decisões-chave, 15. Evolução, 1. Visão geral, 2. Contexto do sistema, 3.1. Responsabilidades, permissões e dependências (+15 more)

### Community 80 - "process_stats/mod.rs"
Cohesion: 0.12
Nodes (6): current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 81 - "Preview"
Cohesion: 0.24
Nodes (7): background(), dismiss(), hover(), post(), Preview, with_preview(), with_preview_now()

### Community 82 - "MenuAction"
Cohesion: 0.13
Nodes (22): AppMenuFacts, click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore (+14 more)

### Community 83 - "solid"
Cohesion: 0.34
Nodes (4): solid(), Ctx, ellipsize(), fade()

### Community 84 - "items/mod.rs"
Cohesion: 0.14
Nodes (6): to_image(), connect(), ItemsPage, pin_target_text(), pin_target_text_per_kind(), Shared

### Community 85 - "IslandButton"
Cohesion: 0.15
Nodes (11): BUTTONS, Content, hit_test(), IslandButton, Next, OpenNotice, PlayPause, Previous (+3 more)

### Community 86 - "old_path"
Cohesion: 0.20
Nodes (17): cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back(), roll_back(), running_exe_can_be_swapped_and_rolled_back(), sibling() (+9 more)

### Community 87 - "WindowId"
Cohesion: 0.25
Nodes (10): WindowId, window_icon_resource(), app_windows(), ComApartment, existing(), hwnd_of(), integration_own_window_lifecycle(), show_async() (+2 more)

### Community 88 - "PremulImage"
Cohesion: 0.20
Nodes (13): add_hairline(), blit_over(), filled_tile(), fit(), place_centered(), axis_weights(), PremulImage, red_edge_has_no_dark_halo() (+5 more)

### Community 89 - "DropInput"
Cohesion: 0.14
Nodes (8): DropInput, Drop, Leave, Over, Recycle, DropTarget, Registration, Sink

### Community 90 - "application/monitors/mod.rs"
Cohesion: 0.27
Nodes (12): covered_monitor(), full_screen_is_per_monitor_and_sticky(), full_screen_step(), mon(), only_a_window_covering_the_whole_monitor_is_full_screen(), perf_sample(), pick(), picks_choice_then_primary_then_first() (+4 more)

### Community 91 - "tokens/mod.rs"
Cohesion: 0.18
Nodes (15): Appearance, Preset, ClassicFrosted, Minimal, ModernGlass, Solid, PRESETS, PRESETS (+7 more)

### Community 92 - "DockItem"
Cohesion: 0.11
Nodes (18): DockItem, App, Clock, Divider, RecycleBin, Search, Settings, ShowDesktop (+10 more)

### Community 93 - "IconKey"
Cohesion: 0.24
Nodes (6): decode(), encode(), IconCache, IconKey, Reader, Reader<'a>

### Community 94 - "HoverAction"
Cohesion: 0.19
Nodes (12): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+4 more)

### Community 95 - "paint"
Cohesion: 0.24
Nodes (13): baseline(), CardRects, cross(), draw_icon(), ellipsize(), fill_rrect(), paint(), painter() (+5 more)

### Community 96 - "AnimationClock"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 97 - "Theme"
Cohesion: 0.15
Nodes (13): CornerRadiusMode, Capsule, Fixed, Theme, Dark, Light, System, BACKGROUND_PRESETS (+5 more)

### Community 98 - "on_tray_message"
Cohesion: 0.25
Nodes (9): delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), MenuEntry, on_tray_message(), remove_tray_icon_on_crash(), show_context_menu(), show_menu() (+1 more)

### Community 99 - "DockTokens"
Cohesion: 0.16
Nodes (3): DockTokens, Metrics, .DEFAULT

### Community 100 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 101 - "PreviewHit"
Cohesion: 0.19
Nodes (11): hit_test(), is_media_source(), media_source_matches_aumid_or_exe_name(), MediaButton, Next, PlayPause, Previous, PreviewHit (+3 more)

### Community 102 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 103 - "panic/mod.rs"
Cohesion: 0.22
Nodes (6): CALLS, CLEANUPS, every_panic_runs_cleanups(), install_panic_hook(), register_crash_cleanup(), run_crash_cleanups()

### Community 105 - "pages/windows/mod.rs"
Cohesion: 0.23
Nodes (6): IndicatorStyle, Dot, Line, INDICATOR_STYLES, windows_page_roundtrips_and_clamps_delay(), WindowsPage

### Community 106 - "pages/animations/mod.rs"
Cohesion: 0.23
Nodes (6): MagnifyStyle, Grow, Lens, AnimationsPage, MAGNIFY_STYLES, motion_choices_roundtrip()

### Community 108 - "Ctx"
Cohesion: 0.33
Nodes (3): Ctx, fit_text(), TrayPanelPainter

### Community 109 - "Notice"
Cohesion: 0.36
Nodes (7): toast_text(), fresh(), fresh_is_the_newest_unseen_and_counts_the_rest(), Notice, notice(), notice_line(), toast_line()

### Community 110 - "paths/mod.rs"
Cohesion: 0.40
Nodes (10): APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env(), log_dir(), override_wins_and_empty_is_unset(), windows_log_dir() (+2 more)

### Community 111 - "App"
Cohesion: 0.20
Nodes (3): App, hud_opacity(), hud_timing()

### Community 112 - "core/mic/mod.rs"
Cohesion: 0.29
Nodes (8): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), mic_line(), mic_line_names_the_first_app_and_counts_the_rest(), MicApp, name_prefers_session_then_stem()

### Community 113 - "window_info"
Cohesion: 0.35
Nodes (10): emit(), emit_snapshot(), exclude_pid(), reconcile(), win_event_proc(), traits_of(), window_aumid(), window_id() (+2 more)

### Community 114 - "Item"
Cohesion: 0.18
Nodes (10): Item, About, CheckUpdates, Header, OpenSettings, Quit, ToggleDock, ToggleTheme (+2 more)

### Community 115 - ".on_platform"
Cohesion: 0.27
Nodes (7): explorer_restarted(), shutdown(), load_fonts(), run(), start(), animations_enabled(), apps_use_light_theme()

### Community 119 - "pages/system/mod.rs"
Cohesion: 0.27
Nodes (4): probe_reasons_are_all_translated(), reason_code(), REASON_OTHER, SystemPage

### Community 120 - "OpenTarget"
Cohesion: 0.22
Nodes (7): App, OpenTarget, ConfigFolder, Issues, LogFolder, ReleasePage, Repository

### Community 121 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 122 - "TrayMenuState"
Cohesion: 0.36
Nodes (4): build_menu(), native_menu_has_layout_flags(), SHOWN, TrayMenuState

### Community 123 - "RowKind"
Cohesion: 0.25
Nodes (8): RowKind, Choice, Link, Note, Section, Toggle, Volume, Wifi

### Community 125 - "schema/control_center/mod.rs"
Cohesion: 0.48
Nodes (4): ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize

### Community 126 - "TrayAction"
Cohesion: 0.33
Nodes (6): TrayAction, Command, ContextMenuPick, SetAutostart, ShowAbout, ToggleTheme

### Community 128 - "Layout"
Cohesion: 0.33
Nodes (5): Layout, .BAR_PADDING, .BOTTOM_MARGIN, .ICON_SIZE, .ICON_SPACING

### Community 129 - "diff"
Cohesion: 0.53
Nodes (6): Change, Changed, Created, Destroyed, None, diff()

### Community 130 - "10. Fluxos principais"
Cohesion: 0.33
Nodes (6): 10.1. Abertura de aplicativo, 10.2. Detecção de janelas, 10.3. Pipeline de ícones (ADR-015, Proposta), 10.4. Persistência de configurações, 10.5. Integração com o Windows, 10. Fluxos principais

### Community 132 - "DockFonts"
Cohesion: 0.50
Nodes (3): DockFonts, PainterError, InvalidTextFont

### Community 133 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Dwelling, Grace, Idle, Open

### Community 134 - "8. Contratos internos e fluxo de eventos"
Cohesion: 0.50
Nodes (4): 8.1. Contratos, 8.2. Fluxo de eventos, 8.3. Ciclo de vida da aplicação, 8. Contratos internos e fluxo de eventos

### Community 135 - "4. Tokens"
Cohesion: 0.50
Nodes (4): 4.1 Geometria e espaçamento, 4.2 Material, borda e opacidade, 4.3 Magnificação, movimento e tipografia, 4. Tokens

## Knowledge Gaps
- **231 isolated node(s):** `Continuous`, `Follow`, `On`, `Off`, `Snap` (+226 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1003 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppId` connect `AppId` to `shell/mod.rs`, `render_test.rs`, `application/preview/mod.rs`, `windows/icons/mod.rs`, `core/dock/mod.rs`, `view/mod.rs`, `window_manager/mod.rs`, `events/mod.rs`, `store/mod.rs`, `presentation/control_center/mod.rs`, `dock_painter/mod.rs`, `Command`, `PinnedApp`, `App`, `.command`, `drop_target/mod.rs`, `catalog/mod.rs`, `taskbar_pins/mod.rs`, `MenuAction`, `items/mod.rs`, `PreviewHit`, `Target`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `Rgba` (e.g. with `.fill_rrect()` and `.stroke_rrect()`) actually correct?**
  _`Rgba` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Continuous`, `Follow`, `On` to the rest of the system?**
  _231 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `os_err` be split into smaller, more focused modules?**
  _Cohesion score 0.10121457489878542 - nodes in this community are weakly interconnected._
- **Why does `RgbaImage` connect `RgbaImage` to `shell/mod.rs`, `render_test.rs`, `tests.rs`, `application/preview/mod.rs`, `windows/media/mod.rs`, `windows/icons/mod.rs`, `view/mod.rs`, `application/island/mod.rs`, `recycle_bin/mod.rs`, `island_painter/mod.rs`, `Island`, `presentation/control_center/mod.rs`, `AppId`, `normalize/mod.rs`, `dock_painter/mod.rs`, `tile/mod.rs`, `preview_painter/mod.rs`, `cache/mod.rs`, `solid`, `items/mod.rs`, `PremulImage`, `IconKey`, `paint`, `Target`?**
  _High betweenness centrality (0.048) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `App` (e.g. with `MultiDock` and `TrayPanels`) actually correct?**
  _`App` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `display/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08019323671497584 - nodes in this community are weakly interconnected._