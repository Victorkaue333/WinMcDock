# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 191 files · ~231,179 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 4167 nodes · 10583 edges · 162 communities (137 shown, 25 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 571 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8bbb168d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- os_err
- launch_error
- display/mod.rs
- [Não publicado][Não publicado]
- wifi/mod.rs
- shell_keys/mod.rs
- application/preview/mod.rs
- dock_painter/mod.rs
- input_lang/mod.rs
- DockWindow
- render_test.rs
- tests.rs
- RgbaImage
- tray_panel_painter/mod.rs
- windows/media/mod.rs
- tray/mod.rs
- windows/icons/mod.rs
- multi_dock/mod.rs
- App
- core/dock/mod.rs
- windows/mic/mod.rs
- application/primary_bar/mod.rs
- appbar/mod.rs
- taskbar/mod.rs
- window_manager/mod.rs
- events/mod.rs
- last_os_error
- tray_panel_window/mod.rs
- live/mod.rs
- RowKind
- application/island/mod.rs
- launch/mod.rs
- PlatformError
- recycle_bin/mod.rs
- windows/primary_bar/mod.rs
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
- animation/motion/mod.rs
- PreviewWindow
- shell/mod.rs
- material.rs
- os_error
- autostart/mod.rs
- Integração com a Plataforma — WinMcDock
- notifications/mod.rs
- general/mod.rs
- update/mod.rs
- UpdateError
- Command
- autohide/mod.rs
- window_info
- winmcdock
- shell/icons/mod.rs
- run
- drop_target/mod.rs
- preview_painter/mod.rs
- shell/tray_panel/mod.rs
- catalog/mod.rs
- cache/mod.rs
- PCWSTR
- animation/minimize/mod.rs
- view/mod.rs
- taskbar_pins/mod.rs
- keyboard/mod.rs
- DESIGN.md — WinMcDock
- ARCHITECTURE — WinMcDock
- process_stats/mod.rs
- Host
- MenuAction
- Config
- pages/windows/mod.rs
- .refresh
- old_path
- warn
- NavKey
- shell/system/mod.rs
- probe/mod.rs
- core/drag/mod.rs
- DockItem
- uia/mod.rs
- pages/animations/mod.rs
- tile/mod.rs
- core/media/mod.rs
- Root_Impl
- TrayMenuState
- .keyboard_leave
- Ev
- PrimaryBar
- Version
- .command
- shell/minimize/mod.rs
- .autohide_update
- OpenTarget
- shell/minimize/mod.rs
- PhysicalRect
- Notice
- paths/mod.rs
- .kick
- core/mic/mod.rs
- app_windows
- Item
- launcher/mod.rs
- desktop/mod.rs
- shell/dock/mod.rs
- ThumbOverlay
- Settings
- pages/appearance/mod.rs
- LevelBars
- ComApartment
- SystemControlKind
- Rgba
- PCWSTR
- PRD — WinMcDock
- app_autostart/mod.rs
- Layout
- diff
- 10. Fluxos principais
- to_image
- LayoutPage
- MonitorTarget
- process_control/mod.rs
- logging/mod.rs
- DockTokens
- magnify/mod.rs
- instance/mod.rs
- MicActivity
- .on_callback
- application/monitors/mod.rs
- PremulImage
- AnimationClock
- DockState
- PinnedApp
- state
- .check_update
- pathbuf
- PCWSTR
- .launch
- MeterWorker
- Watch
- pages/system/mod.rs
- node
- DropInput

## God Nodes (most connected - your core abstractions)
1. `AppId` - 93 edges
2. `Config` - 90 edges
3. `Rgba` - 82 edges
4. `RgbaImage` - 81 edges
5. `WindowId` - 74 edges
6. `App` - 61 edges
7. `DockItem` - 55 edges
8. `PinnedApp` - 51 edges
9. `Island` - 46 edges
10. `os_err()` - 46 edges

## Surprising Connections (you probably didn't know these)
- `ACCENT_SWATCHES` --references--> `Rgba`  [EXTRACTED]
  desktop/src/presentation/control_center/pages/appearance/mod.rs → desktop/src/config/schema/appearance/mod.rs
- `BACKGROUND_PRESETS` --references--> `Rgba`  [EXTRACTED]
  desktop/src/presentation/control_center/pages/appearance/mod.rs → desktop/src/config/schema/appearance/mod.rs
- `rgb()` --references--> `Rgba`  [EXTRACTED]
  desktop/src/presentation/control_center/pages/appearance/mod.rs → desktop/src/config/schema/appearance/mod.rs
- `vgrad()` --references--> `Rgba`  [INFERRED]
  desktop/src/presentation/dock_painter/mod.rs → desktop/src/config/schema/appearance/mod.rs
- `c()` --references--> `Rgba`  [EXTRACTED]
  desktop/src/presentation/island_painter/mod.rs → desktop/src/config/schema/appearance/mod.rs

## Import Cycles
- 1-file cycle: `desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/system/mod.rs`
- 1-file cycle: `desktop/src/platform/windows/audio_devices/mod.rs -> desktop/src/platform/windows/audio_devices/mod.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store/mod.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/config/schema/appearance/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/appearance/mod.rs`
- 2-file cycle: `desktop/src/config/schema/behavior/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/behavior/mod.rs`
- 2-file cycle: `desktop/src/config/schema/indicators/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/indicators/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/appearance/mod.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/application/shell/icons/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons/mod.rs`
- 2-file cycle: `desktop/src/core/command/mod.rs -> desktop/src/core/dock/mod.rs -> desktop/src/core/command/mod.rs`
- 2-file cycle: `desktop/src/application/multi_dock/autohide.rs -> desktop/src/application/multi_dock/mod.rs -> desktop/src/application/multi_dock/autohide.rs`
- 2-file cycle: `desktop/src/application/shell/drag/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag/mod.rs`
- 2-file cycle: `desktop/src/icons/normalize/mod.rs -> desktop/src/icons/tile/mod.rs -> desktop/src/icons/normalize/mod.rs`
- 3-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/items/mod.rs -> desktop/src/presentation/control_center/mod.rs -> desktop/src/presentation/control_center/mapping.rs`

## Communities (162 total, 25 thin omitted)

### Community 0 - "os_err"
Cohesion: 0.12
Nodes (12): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+4 more)

### Community 1 - "launch_error"
Cohesion: 0.22
Nodes (9): integration_open_with_passes_paths(), item_array(), launch_error(), launch_errors_are_typed(), open_with(), Pidl, reveal_in_explorer(), shell_execute() (+1 more)

### Community 2 - "display/mod.rs"
Cohesion: 0.09
Nodes (17): collect_monitor(), DEFAULT_DPI, foreground_probe(), from_wide(), handles(), id_is_stable_and_ignores_padding(), monitor_id(), monitor_info() (+9 more)

### Community 3 - "[Não publicado][Não publicado]"
Cohesion: 0.33
Nodes (6): Adicionado, Alterado, Changelog — WinMcDock, Corrigido, [Não publicado][Não publicado], Removido

### Community 4 - "wifi/mod.rs"
Cohesion: 0.07
Nodes (19): WifiNetwork, adapter_present(), Client, CLIENT_VERSION, connect(), connected(), lists_networks_read_only(), network() (+11 more)

### Community 5 - "shell_keys/mod.rs"
Cohesion: 0.04
Nodes (32): open_shell(), chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), class_of(), decoded(), flyout_event(), flyout_hide_ends_the_watch_only_after_it_was_seen() (+24 more)

### Community 6 - "application/preview/mod.rs"
Cohesion: 0.13
Nodes (13): background(), dismiss(), FADE_FRAME, hover(), is_open(), post(), Preview, Shown (+5 more)

### Community 7 - "dock_painter/mod.rs"
Cohesion: 0.08
Nodes (24): Ctx, DockPainter, ICON_SIZES_PER_APP, IconEntry, resample(), scaled_icon(), vgrad(), volume_bars() (+16 more)

### Community 8 - "input_lang/mod.rs"
Cohesion: 0.11
Nodes (12): current(), display_name(), languages(), layout_name(), lists_installed_languages(), LOCALE_NAME_MAX_LENGTH, LOCALE_SLOCALIZEDDISPLAYNAME, locale_tag() (+4 more)

### Community 9 - "DockWindow"
Cohesion: 0.08
Nodes (21): CLASS_NAME, DockWindow, dpi_comes_from_low_word(), dpi_from_wparam(), input_during_os_call_is_deferred_with_one_flush(), input_inside_callback_is_delivered_after_it_in_order(), lp(), lparam_point() (+13 more)

### Community 10 - "render_test.rs"
Cohesion: 0.14
Nodes (5): perf_sample(), ProcessSample, dock_preview(), Headless, render_pages_headless()

### Community 11 - "tests.rs"
Cohesion: 0.22
Nodes (25): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), hit_test_finds_item_and_capsule(), icon(), item_boxes_grow_around_the_rest_centre_under_the_pointer() (+17 more)

### Community 12 - "RgbaImage"
Cohesion: 0.16
Nodes (4): RgbaImage, decode(), Reader, Reader<'a>

### Community 13 - "tray_panel_painter/mod.rs"
Cohesion: 0.06
Nodes (57): InputLanguage, NetworkStatus, c(), Ctx, device_icon(), devices(), fit_text(), frame_size() (+49 more)

### Community 14 - "windows/media/mod.rs"
Cohesion: 0.09
Nodes (27): MediaSnapshot, bind(), Bound, command(), cpu_time(), current_cover(), current_media(), current_session() (+19 more)

### Community 15 - "tray/mod.rs"
Cohesion: 0.04
Nodes (15): ICON_HWND, ICON_RESOURCE_ID, ICON_UID, load_icon(), MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER (+7 more)

### Community 16 - "windows/icons/mod.rs"
Cohesion: 0.07
Nodes (25): alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract(), hicon_to_rgba() (+17 more)

### Community 17 - "multi_dock/mod.rs"
Cohesion: 0.15
Nodes (11): ItemAnchor, Mirror, MirrorAction, Activate, Hover, Menu, Volume, MultiDock (+3 more)

### Community 18 - "App"
Cohesion: 0.21
Nodes (6): background(), post(), App, open_uri(), try_or_fallback(), cursor_pos()

### Community 19 - "core/dock/mod.rs"
Cohesion: 0.17
Nodes (32): app(), app_names(), SystemControl, duplicate_pins_are_dropped(), exe_pin(), foreground_is_exclusive(), groups(), items_follow_rf002_order() (+24 more)

### Community 20 - "windows/mic/mod.rs"
Cohesion: 0.09
Nodes (11): active_app(), cpu_time(), exe_description_from_version_resource(), file_description(), mic_activity_capability(), process_image_path(), real_mic_snapshot_and_idle_cost(), Registrations (+3 more)

### Community 21 - "application/primary_bar/mod.rs"
Cohesion: 0.16
Nodes (15): anchor(), anchor_in(), apply(), auto_hide_releases_and_reserves_the_strip(), each_monitor_anchors_to_its_own_strip(), explorer_restarted(), off_paths_without_a_running_bar_are_noops(), prepare() (+7 more)

### Community 22 - "appbar/mod.rs"
Cohesion: 0.10
Nodes (11): AppBar, appbar_data(), callback_message(), MAX_BARS, monitor_rect(), rect_conversion_clamps_inverted(), REGISTERED, remove_appbar_now() (+3 more)

### Community 23 - "taskbar/mod.rs"
Cohesion: 0.07
Nodes (47): CALLS, CLEANUPS, every_panic_runs_cleanups(), install_panic_hook(), register_crash_cleanup(), run_crash_cleanups(), Active, ACTIVE (+39 more)

### Community 24 - "window_manager/mod.rs"
Cohesion: 0.06
Nodes (13): app_id_from(), app_traits(), aumid_wins_over_executable_path(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), is_app_window(), own_pid() (+5 more)

### Community 25 - "events/mod.rs"
Cohesion: 0.07
Nodes (28): drain_commands(), emit(), emit_action(), emit_snapshot(), exclude_pid(), HOOK_RANGES, integration_events_latency_and_clean_shutdown(), live_hooks() (+20 more)

### Community 26 - "last_os_error"
Cohesion: 0.08
Nodes (18): manual_present_key_and_hide(), PanelInput, CaptureLost, Deactivated, Key, Leave, Move, Press (+10 more)

### Community 27 - "tray_panel_window/mod.rs"
Cohesion: 0.05
Nodes (12): APP_ICON_ID, CLASS, DEFAULT_DPI, MK_BUTTONS, WM_FLUSH_INPUT, CLASS, CLASS_NAME, CLASS (+4 more)

### Community 28 - "live/mod.rs"
Cohesion: 0.12
Nodes (20): ALL_MONITORS, connect(), cores(), cpu_is_share_of_all_cores(), cpu_percent(), CPU_SAMPLES, decimal_comma(), LivePages (+12 more)

### Community 29 - "RowKind"
Cohesion: 0.25
Nodes (8): RowKind, Choice, Link, Note, Section, Toggle, Volume, Wifi

### Community 30 - "application/island/mod.rs"
Cohesion: 0.09
Nodes (20): ANIM_FRAME, DWELL, either_full_screen_source_hides_the_island(), EQ_FRAME, LEAVE_DELAY, load_fonts(), MIC_SHOW, MORPH (+12 more)

### Community 31 - "launch/mod.rs"
Cohesion: 0.08
Nodes (27): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), ALL, amplitudes_follow_the_icon_size(), BOUNCE_PAUSE (+19 more)

### Community 32 - "PlatformError"
Cohesion: 0.25
Nodes (7): find(), radio_on(), RadioType, Bluetooth, WiFi, reads_radios_read_only(), set_radio()

### Community 33 - "recycle_bin/mod.rs"
Cohesion: 0.08
Nodes (6): empty(), icon(), is_full(), open(), reads_state_and_icons(), recycle()

### Community 34 - "windows/primary_bar/mod.rs"
Cohesion: 0.08
Nodes (14): auto_hide_releases_and_off_reserves_again(), create_window(), run(), SETTLE_TIMER, SETTLE_TIMER_MS, strip_step(), StripStep, Nothing (+6 more)

### Community 35 - "super"
Cohesion: 0.06
Nodes (15): Accessibility, Animations, ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize, Icons, IconStyle (+7 more)

### Community 36 - "Requisitos funcionais"
Cohesion: 0.07
Nodes (30): Requisitos funcionais, RF-001 — Dock flutuante, RF-002 — Interface unificada, RF-003 — Ícones reais dos aplicativos, RF-004 — Gerenciamento de aplicativos, RF-005 — Gerenciamento de janelas, RF-006 — Dynamic Magnification, RF-007 — Indicadores de execução (+22 more)

### Community 38 - "island_painter/mod.rs"
Cohesion: 0.07
Nodes (30): solid(), app_label(), BUTTONS, c(), Content, Ctx, ellipsize(), fade() (+22 more)

### Community 39 - "Decisões de Arquitetura (ADR) — WinMcDock"
Cohesion: 0.08
Nodes (25): ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime, ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`), ADR-003 — Slint como framework de UI e licença do Slint, ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`, ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco, ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local, ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência, ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal (+17 more)

### Community 40 - "audio_devices/mod.rs"
Cohesion: 0.11
Nodes (14): CLSID_POLICY_CONFIG_CLIENT, device_id(), DeviceClient, DeviceWatch, enumerator(), friendly_name(), lists_outputs_read_only(), output_devices() (+6 more)

### Community 41 - "windows/updater/mod.rs"
Cohesion: 0.05
Nodes (11): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), http_get(), Internet, RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS (+3 more)

### Community 42 - "CLAUDE.md — WinMcDock"
Cohesion: 0.11
Nodes (19): 10. Design system, 11. Segurança e privacidade, 12. Dependências, 13. Fluxo de trabalho, 14. Registro de decisões, 15. Orquestração de agentes, 16. Política de alterações na documentação, 17. Nunca faça (guardrails) (+11 more)

### Community 43 - "store/mod.rs"
Cohesion: 0.11
Nodes (31): ConfigError, Io, Serialize, SCHEMA_VERSION, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults() (+23 more)

### Community 46 - "presentation/control_center/mod.rs"
Cohesion: 0.11
Nodes (16): CLASS, apply_language(), CatalogApp, ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks (+8 more)

### Community 48 - "AppId"
Cohesion: 0.07
Nodes (26): windows_changed(), AppId, aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), launched_by(), RunningApp, serde_roundtrip_is_identity(), String (+18 more)

### Community 49 - "normalize/mod.rs"
Cohesion: 0.13
Nodes (36): add_hairline(), alpha(), bbox(), bench_normalize_256_to_64(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles(), filled_tile() (+28 more)

### Community 50 - "animation/motion/mod.rs"
Cohesion: 0.10
Nodes (23): easings_hit_endpoints(), exp_smooth(), exp_smooth_is_step_independent(), lerp(), MagnifyMode, Disabled, Smooth, Snap (+15 more)

### Community 51 - "PreviewWindow"
Cohesion: 0.09
Nodes (12): class_of(), cpu_time(), live_thumbnail_in_layered_popup(), PreviewWindow, pump_for(), register_class(), Shared, Surface (+4 more)

### Community 52 - "shell/mod.rs"
Cohesion: 0.17
Nodes (11): ANIM_MAGNIFY, App, load_fonts(), run(), SAVE_DELAY, start(), with_app(), hide_tooltip() (+3 more)

### Community 53 - "material.rs"
Cohesion: 0.27
Nodes (5): body(), fill(), halo(), lgrad(), paint_theme_card()

### Community 54 - "os_error"
Cohesion: 0.08
Nodes (10): BgraFrame, IslandWindow, manual_level_bars_cost(), pump(), register_class(), Shared, Surface, translate() (+2 more)

### Community 55 - "autostart/mod.rs"
Cohesion: 0.14
Nodes (9): builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME, WindowsPlatform (+1 more)

### Community 56 - "Integração com a Plataforma — WinMcDock"
Cohesion: 0.22
Nodes (9): 1. Matriz de compatibilidade, 2. Capabilities e fallbacks, 3. APIs Windows candidatas, 4. Tecnologias Linux candidatas, 5. Não usar como caminho principal, 6.1 Resultados das PoCs executadas (17/dez/2026), 6. Provas de conceito (PoC-01..PoC-22), Fontes (+1 more)

### Community 57 - "notifications/mod.rs"
Cohesion: 0.13
Nodes (20): access(), ask_notification_access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch, notification_access() (+12 more)

### Community 58 - "general/mod.rs"
Cohesion: 0.14
Nodes (11): Behavior, .HIDE_DELAY_MS, .SHOW_DELAY_MS, Language, En, PtBr, System, auto_hide_round_trips_and_delays_stay_in_range() (+3 more)

### Community 59 - "update/mod.rs"
Cohesion: 0.11
Nodes (35): check(), ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix() (+27 more)

### Community 60 - "UpdateError"
Cohesion: 0.11
Nodes (23): install(), expected_sha256(), parse_hex32(), sums_accept_text_and_binary_mode_and_any_case(), sums_refuse_missing_malformed_and_duplicate_lines(), UpdateError, ChecksumMismatch, ChecksumMissing (+15 more)

### Community 61 - "Command"
Cohesion: 0.08
Nodes (24): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+16 more)

### Community 63 - "autohide/mod.rs"
Cohesion: 0.08
Nodes (37): AutoHide, disabling_shows_at_once(), edge_touch_shorter_than_show_delay_does_not_reveal(), full_cycle_with_delays_and_slides(), hidden_at(), holds_keep_it_shown_and_reveal_it(), input(), Inputs (+29 more)

### Community 64 - "window_info"
Cohesion: 0.24
Nodes (8): collect_window(), GetApplicationUserModelId(), process_aumid(), process_image_path(), traits_of(), window_aumid(), window_info(), window_title()

### Community 66 - "shell/icons/mod.rs"
Cohesion: 0.21
Nodes (4): file_stamp(), IconJob, spawn_icon_worker(), DEFAULT_MEMORY_LIMIT_BYTES

### Community 67 - "run"
Cohesion: 0.17
Nodes (13): ActionSink, Context, create_window(), install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread (+5 more)

### Community 68 - "drop_target/mod.rs"
Cohesion: 0.08
Nodes (16): all_files(), APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), drop_lands_on_bin_pin_or_app_icon(), DropZones, file_paths(), Landing (+8 more)

### Community 69 - "preview_painter/mod.rs"
Cohesion: 0.04
Nodes (79): PainterError, InvalidTextFont, baseline(), c(), CardRects, compact_cards_stack_with_icon_left_and_no_thumbnail_box(), cross(), DARK (+71 more)

### Community 70 - "shell/tray_panel/mod.rs"
Cohesion: 0.06
Nodes (47): only_the_three_segments_have_panels(), OpenPanel, panel_kind(), TrayPanels, apply_device_change(), bars_cover_the_range(), close_decisions(), default_move_follows_windows_not_the_click() (+39 more)

### Community 71 - "catalog/mod.rs"
Cohesion: 0.12
Nodes (11): build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw(), real_catalog() (+3 more)

### Community 72 - "cache/mod.rs"
Cohesion: 0.14
Nodes (21): disk_roundtrip_and_stamp_invalidation(), encode(), Entry, EXT, get(), hash_is_stable_and_key_sensitive(), IconCache, IconKey (+13 more)

### Community 74 - "animation/minimize/mod.rs"
Cohesion: 0.16
Nodes (17): Direction, IntoIcon, OutOfIcon, DURATION, FADE_FROM, fit_keeps_the_aspect_and_centres(), Flight, FlightFrame (+9 more)

### Community 75 - "view/mod.rs"
Cohesion: 0.07
Nodes (42): app_file(), app_file_and_open_with_targets(), app_of(), bgra_premul_to_rgba(), blank_icon_falls_back_to_the_next_source(), blank_icons_are_detected(), default_pins(), default_pins_pick_by_identity_in_order() (+34 more)

### Community 76 - "taskbar_pins/mod.rs"
Cohesion: 0.14
Nodes (18): LaunchTarget, AppUserModelId, Executable, Shortcut, is_file_path(), display_name(), exe_target(), exe_target_for() (+10 more)

### Community 77 - "keyboard/mod.rs"
Cohesion: 0.07
Nodes (28): HK_ENTER, hotkey_combo(), hotkeys_map_to_distinct_combos_and_off_is_none(), IDLE_EXIT, Keyboard, Published, REVEAL_SETTLE, VK_APPS (+20 more)

### Community 78 - "DESIGN.md — WinMcDock"
Cohesion: 0.08
Nodes (26): 10. Temas, 11. Tipografia, 12. Acessibilidade, 13. Identidade da marca, 14. Paleta e tokens semânticos, 15. Control Center e componentes, 16. Nunca faça, 17. Ilha (+18 more)

### Community 79 - "ARCHITECTURE — WinMcDock"
Cohesion: 0.07
Nodes (27): 11. Tratamento de erros e diagnóstico, 12. Outras decisões estruturais, 13. Riscos arquiteturais, 14. Decisões-chave, 15. Evolução, 1. Visão geral, 2. Contexto do sistema, 3.1. Responsabilidades, permissões e dependências (+19 more)

### Community 80 - "process_stats/mod.rs"
Cohesion: 0.12
Nodes (6): current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 81 - "Host"
Cohesion: 0.19
Nodes (9): Extra, Host, PrimaryBarEvent, Extras, Failed, FullScreen, Reserved, with_host() (+1 more)

### Community 82 - "MenuAction"
Cohesion: 0.08
Nodes (34): app_item(), click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore (+26 more)

### Community 83 - "Config"
Cohesion: 0.19
Nodes (10): anchor_top(), check(), peak_icon(), popup_sits_just_above_the_capsule_or_the_magnified_icon(), rect(), magnify_params(), motion_policy(), Config (+2 more)

### Community 84 - "pages/windows/mod.rs"
Cohesion: 0.17
Nodes (12): IndicatorStyle, Dot, Line, minimize_settings_default_to_scale_without_section(), MinimizeEffect, None, Scale, Windows (+4 more)

### Community 85 - ".refresh"
Cohesion: 0.18
Nodes (8): apply(), ask_notification_access(), background(), post(), send_command(), set_full_screen(), start_mic_watch(), start_watch()

### Community 86 - "old_path"
Cohesion: 0.20
Nodes (17): cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back(), roll_back(), running_exe_can_be_swapped_and_rolled_back(), sibling() (+9 more)

### Community 87 - "warn"
Cohesion: 0.10
Nodes (6): open(), ANIM_DRAG, SHIFT_DURATION, Updater, GITHUB_OWNER, GITHUB_REPO

### Community 88 - "NavKey"
Cohesion: 0.22
Nodes (9): NAV_KEYS, NavKey, Activate, End, Home, Leave, Left, Menu (+1 more)

### Community 89 - "shell/system/mod.rs"
Cohesion: 0.13
Nodes (13): ANIM_HUD, chevron_anchor_is_in_screen_coordinates(), open_system_surface(), screen_x(), tray_chevron(), SystemSurface, Bluetooth, InputSwitcher (+5 more)

### Community 90 - "probe/mod.rs"
Cohesion: 0.09
Nodes (17): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, BACKDROP_MIN_BUILD, battery_flags(), battery_from_flag() (+9 more)

### Community 91 - "core/drag/mod.rs"
Cohesion: 0.19
Nodes (12): Drag, drag_started(), drag_target(), DRAG_THRESHOLD_PX, DragTarget, Pin, Stay, Unpin (+4 more)

### Community 92 - "DockItem"
Cohesion: 0.08
Nodes (44): A11yNode, A11yRole, Button, ListItem, app(), app_states_are_spoken(), build_tree(), diff() (+36 more)

### Community 93 - "uia/mod.rs"
Cohesion: 0.09
Nodes (13): Hotkey, attach(), detach(), Handler, hwnd_of(), Item, on_message(), register_hotkey() (+5 more)

### Community 94 - "pages/animations/mod.rs"
Cohesion: 0.18
Nodes (7): Magnification, MagnifyStyle, Grow, Lens, MAGNIFY_STYLES, motion_choices_roundtrip(), ICON_STYLES

### Community 95 - "tile/mod.rs"
Cohesion: 0.14
Nodes (24): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+16 more)

### Community 96 - "core/media/mod.rs"
Cohesion: 0.53
Nodes (4): debug_hides_text(), position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 97 - "Root_Impl"
Cohesion: 0.11
Nodes (3): Item_Impl, Root_Impl, runtime_id()

### Community 98 - "TrayMenuState"
Cohesion: 0.15
Nodes (13): build_menu(), delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), native_menu_has_layout_flags(), on_tray_message(), remove_tray_icon_on_crash(), show_context_menu() (+5 more)

### Community 100 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 102 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 103 - ".command"
Cohesion: 0.07
Nodes (12): shutdown(), App, App, App, App, App, App, quit_loop() (+4 more)

### Community 104 - "shell/minimize/mod.rs"
Cohesion: 0.29
Nodes (6): Active, HANDOFF, Minimize, rect_of(), SECTION_INSET, FRAME_INTERVAL

### Community 106 - "OpenTarget"
Cohesion: 0.22
Nodes (7): App, OpenTarget, ConfigFolder, Issues, LogFolder, ReleasePage, Repository

### Community 107 - "shell/minimize/mod.rs"
Cohesion: 0.29
Nodes (6): App, physical(), union(), log_err(), set_transitions_disabled(), item_boxes()

### Community 108 - "PhysicalRect"
Cohesion: 0.83
Nodes (3): frame_bounds(), physical(), restore_bounds()

### Community 109 - "Notice"
Cohesion: 0.38
Nodes (6): fresh(), fresh_is_the_newest_unseen_and_counts_the_rest(), Notice, notice(), notice_line(), toast_line()

### Community 110 - "paths/mod.rs"
Cohesion: 0.40
Nodes (10): APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env(), log_dir(), override_wins_and_empty_is_unset(), windows_log_dir() (+2 more)

### Community 111 - ".kick"
Cohesion: 0.14
Nodes (5): App, App, hud_opacity(), hud_timing(), reduced_motion()

### Community 112 - "core/mic/mod.rs"
Cohesion: 0.29
Nodes (8): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), mic_line(), mic_line_names_the_first_app_and_counts_the_rest(), MicApp, name_prefers_session_then_stem()

### Community 113 - "app_windows"
Cohesion: 0.28
Nodes (10): WindowId, window_icon_resource(), app_windows(), existing(), hwnd_of(), integration_own_window_lifecycle(), proc(), show_async() (+2 more)

### Community 114 - "Item"
Cohesion: 0.11
Nodes (17): spawn_platform_thread(), Item, About, CheckUpdates, Header, OpenSettings, Quit, ToggleDock (+9 more)

### Community 115 - "launcher/mod.rs"
Cohesion: 0.15
Nodes (3): join_args(), quote_arg(), quoting_follows_commandlinetoargvw_rules()

### Community 117 - "shell/dock/mod.rs"
Cohesion: 0.33
Nodes (4): ANIM_BOUNCE, LAUNCH_TIMEOUT, Launching, foreground_among()

### Community 118 - "ThumbOverlay"
Cohesion: 0.12
Nodes (6): register_class(), Thumb, Thumbnails, ThumbOverlay, unregister(), wndproc()

### Community 119 - "Settings"
Cohesion: 0.06
Nodes (21): Settings, close(), default_roundtrip_is_identity(), every_enum_value_roundtrips(), last_page_roundtrips_and_unknown_falls_back(), numbers_bools_and_background_roundtrip(), out_of_range_values_are_clamped(), PAGE_IDS (+13 more)

### Community 120 - "pages/appearance/mod.rs"
Cohesion: 0.12
Nodes (18): CornerRadiusMode, Capsule, Fixed, idx(), pick(), ACCENT_SWATCHES, BACKGROUND_PRESETS, color() (+10 more)

### Community 121 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 123 - "SystemControlKind"
Cohesion: 0.22
Nodes (8): SystemControlKind, .ALL, Battery, Language, Microphone, Network, TrayOverflow, Volume

### Community 124 - "Rgba"
Cohesion: 0.05
Nodes (71): Appearance, DockTheme, .ALL, Amber, Dew, Dusk, Halo, Linen (+63 more)

### Community 126 - "PRD — WinMcDock"
Cohesion: 0.22
Nodes (9): Backlog priorizado para a primeira implementação desktop (Fase 1), Fluxos principais, Fora de escopo e backlog, Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026), Personas, PRD — WinMcDock, Requisitos não funcionais, Roadmap (+1 more)

### Community 127 - "app_autostart/mod.rs"
Cohesion: 0.14
Nodes (12): command_exe(), is_enabled(), OWN_VALUE, reads_the_program_of_a_run_command(), real_enable_disable_roundtrip(), reg_err(), RUN_KEY, run_values() (+4 more)

### Community 128 - "Layout"
Cohesion: 0.33
Nodes (5): Layout, .BAR_PADDING, .BOTTOM_MARGIN, .ICON_SIZE, .ICON_SPACING

### Community 129 - "diff"
Cohesion: 0.31
Nodes (9): Change, Changed, Created, Destroyed, None, diff(), diff_tracks_create_change_destroy(), group_running_keeps_first_seen_order() (+1 more)

### Community 130 - "10. Fluxos principais"
Cohesion: 0.33
Nodes (6): 10.1. Abertura de aplicativo, 10.2. Detecção de janelas, 10.3. Pipeline de ícones (ADR-015, Proposta), 10.4. Persistência de configurações, 10.5. Integração com o Windows, 10. Fluxos principais

### Community 131 - "to_image"
Cohesion: 0.39
Nodes (3): to_image(), connect(), Shared

### Community 133 - "MonitorTarget"
Cohesion: 0.38
Nodes (6): monitor_target_roundtrips_and_falls_back(), Monitors, MonitorTarget, All, Monitor, Primary

### Community 134 - "process_control/mod.rs"
Cohesion: 0.12
Nodes (8): cursor_pos(), force_quit(), guard_refuses_self_system_and_shell_hosts(), Handle, may_force_quit(), PROTECTED, real_terminate_child_and_refuse_self(), terminate()

### Community 135 - "logging/mod.rs"
Cohesion: 0.14
Nodes (7): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), RotatingFile

### Community 136 - "DockTokens"
Cohesion: 0.08
Nodes (11): a11y_tokens(), apply(), faint_accent_ring_uses_the_contrast_outline(), high_contrast_palette_is_system_colours_and_opaque(), ring_contrast(), high_contrast_colors(), SystemColors, DockTokens (+3 more)

### Community 138 - "magnify/mod.rs"
Cohesion: 0.19
Nodes (22): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+14 more)

### Community 139 - "instance/mod.rs"
Cohesion: 0.18
Nodes (8): ACTIVATE_MESSAGE, WINDOW_CLASS, acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 140 - "MicActivity"
Cohesion: 0.17
Nodes (13): MicActivity, DeviceEvents, MicWatch, Msg, Dirty, Stop, real_mic_self_capture_event(), run_watch() (+5 more)

### Community 141 - ".on_callback"
Cohesion: 0.38
Nodes (4): AppBarNotice, FullScreen, Moved, None

### Community 142 - "application/monitors/mod.rs"
Cohesion: 0.32
Nodes (12): covered_monitor(), full_screen_is_per_monitor_and_sticky(), full_screen_step(), mon(), only_a_window_covering_the_whole_monitor_is_full_screen(), pick(), picks_choice_then_primary_then_first(), rect() (+4 more)

### Community 143 - "PremulImage"
Cohesion: 0.24
Nodes (11): blit_over(), fit(), place_centered(), axis_weights(), PremulImage, red_edge_has_no_dark_halo(), resize(), roundtrip_premul_is_stable() (+3 more)

### Community 145 - "AnimationClock"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 147 - "PinnedApp"
Cohesion: 0.26
Nodes (13): AppMenuFacts, pin_for_running(), running_pins_keep_identity_and_pick_a_launchable_target(), PinnedApp, add_pin(), move_pin(), names(), pin() (+5 more)

### Community 148 - "state"
Cohesion: 0.38
Nodes (4): dock_is_foreground(), item(), none(), state()

### Community 151 - "pathbuf"
Cohesion: 0.19
Nodes (3): connect(), pin_target_text(), pin_target_text_per_kind()

### Community 153 - ".launch"
Cohesion: 0.50
Nodes (3): activate_aumid(), integration_launch_paths(), WindowsPlatform

### Community 156 - "pages/system/mod.rs"
Cohesion: 0.67
Nodes (3): probe_reasons_are_all_translated(), reason_code(), REASON_OTHER

### Community 160 - "node"
Cohesion: 0.39
Nodes (6): A11yAction, Focus, Invoke, node(), not_available(), send()

### Community 163 - "DropInput"
Cohesion: 0.10
Nodes (11): DropInput, Drop, Leave, Open, Over, Recycle, DropTarget, DropTarget_Impl (+3 more)

## Knowledge Gaps
- **292 isolated node(s):** `Io`, `Serialize`, `ModernGlass`, `ClassicFrosted`, `Minimal` (+287 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1162 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppId` connect `AppId` to `application/preview/mod.rs`, `dock_painter/mod.rs`, `render_test.rs`, `windows/icons/mod.rs`, `DockState`, `PinnedApp`, `core/dock/mod.rs`, `pathbuf`, `window_manager/mod.rs`, `events/mod.rs`, `DropInput`, `store/mod.rs`, `presentation/control_center/mod.rs`, `shell/mod.rs`, `Command`, `shell/icons/mod.rs`, `drop_target/mod.rs`, `preview_painter/mod.rs`, `catalog/mod.rs`, `view/mod.rs`, `taskbar_pins/mod.rs`, `keyboard/mod.rs`, `MenuAction`, `warn`, `core/drag/mod.rs`, `DockItem`, `.command`, `.kick`, `shell/dock/mod.rs`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Config` (e.g. with `Appearance` and `SystemItems`) actually correct?**
  _`Config` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Io`, `Serialize`, `ModernGlass` to the rest of the system?**
  _292 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `os_err` be split into smaller, more focused modules?**
  _Cohesion score 0.12477718360071301 - nodes in this community are weakly interconnected._
- **Why does `App` connect `shell/mod.rs` to `os_err`, `dock_painter/mod.rs`, `DockWindow`, `magnify/mod.rs`, `AnimationClock`, `multi_dock/mod.rs`, `PinnedApp`, `DockState`, `App`, `DropInput`, `presentation/control_center/mod.rs`, `AppId`, `autohide/mod.rs`, `shell/icons/mod.rs`, `run`, `shell/tray_panel/mod.rs`, `keyboard/mod.rs`, `Config`, `warn`, `shell/system/mod.rs`, `probe/mod.rs`, `core/drag/mod.rs`, `.command`, `shell/minimize/mod.rs`, `.kick`, `shell/dock/mod.rs`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `Rgba` (e.g. with `.fill_rrect()` and `.stroke_rrect()`) actually correct?**
  _`Rgba` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `display/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09146341463414634 - nodes in this community are weakly interconnected._