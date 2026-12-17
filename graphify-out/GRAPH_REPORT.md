# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 192 files · ~235,693 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 4217 nodes · 10670 edges · 175 communities (153 shown, 22 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 558 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3e696114`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- os_err
- shell/tray_panel/mod.rs
- display/mod.rs
- [Não publicado][Não publicado]
- wifi/mod.rs
- shell_keys/mod.rs
- Preview
- DropTarget
- input_lang/mod.rs
- DockWindow
- render_test.rs
- tests.rs
- Ctx
- tray_panel_painter/mod.rs
- windows/media/mod.rs
- tray/mod.rs
- windows/icons/mod.rs
- multi_dock/mod.rs
- App
- core/dock/mod.rs
- windows/mic/mod.rs
- windows/primary_bar/mod.rs
- appbar/mod.rs
- taskbar/mod.rs
- window_manager/mod.rs
- events/mod.rs
- last_os_error
- tray_panel_window/mod.rs
- MonitorTarget
- PanelAction
- application/island/mod.rs
- launch/mod.rs
- PlatformError
- recycle_bin/mod.rs
- .after_start
- super
- Requisitos funcionais
- solid
- Decisões de Arquitetura (ADR) — WinMcDock
- audio_devices/mod.rs
- windows/updater/mod.rs
- CLAUDE.md — WinMcDock
- store/mod.rs
- application/primary_bar/mod.rs
- Island
- presentation/control_center/mod.rs
- windows/mod.rs
- AppId
- normalize/mod.rs
- autostart/mod.rs
- PreviewWindow
- shell/dock/mod.rs
- material.rs
- os_error
- application/preview/mod.rs
- Integração com a Plataforma — WinMcDock
- notifications/mod.rs
- general/mod.rs
- update/mod.rs
- UpdateError
- Command
- autohide/mod.rs
- shell/mod.rs
- winmcdock
- dock_painter/mod.rs
- hide_native_taskbar
- drop_target/mod.rs
- preview_painter/mod.rs
- core/tray_panel/mod.rs
- catalog/mod.rs
- cache/mod.rs
- PCWSTR
- magnify/mod.rs
- view/mod.rs
- taskbar_pins/mod.rs
- keyboard/mod.rs
- DESIGN.md — WinMcDock
- ARCHITECTURE — WinMcDock
- process_stats/mod.rs
- Host
- MenuAction
- DockTokens
- pages/windows/mod.rs
- Layout
- old_path
- island_painter/mod.rs
- process_control/mod.rs
- animation/motion/mod.rs
- probe/mod.rs
- animation/minimize/mod.rs
- DockItem
- uia/mod.rs
- pages/animations/mod.rs
- tile/mod.rs
- core/media/mod.rs
- Root_Impl
- on_tray_message
- .keyboard_leave
- Ev
- Documentação do WinMcDock
- Version
- with_app
- HoverAction
- .command
- Temas da Dock — spec
- shell/minimize/mod.rs
- PanelKey
- multi_dock/autohide.rs
- paths/mod.rs
- .kick
- DockTheme
- app_windows
- Item
- launcher/mod.rs
- desktop/mod.rs
- AnimationClock
- ThumbOverlay
- Settings
- pages/appearance/mod.rs
- LevelBars
- DockState
- launch_error
- contrast/mod.rs
- shell/icons/mod.rs
- .autohide_update
- app_autostart/mod.rs
- panic/mod.rs
- RgbaImage
- PrimaryBar
- core/drag/mod.rs
- Preset
- .DragEnter
- Notice
- logging/mod.rs
- SystemControlKind
- instance/mod.rs
- Landing
- PlatformEvent
- application/monitors/mod.rs
- IslandButton
- RowKind
- DropInput
- IDataObject
- PinnedApp
- state
- tokens/mod.rs
- Ctx
- items/mod.rs
- .register
- PreviewHit
- keyboard/contrast.rs
- NavKey
- SystemSurface
- PRD — WinMcDock
- monitors/autohide.rs
- TrayMenuState
- node
- .tray_anchor
- app/mod.rs
- TrayAction
- Tray
- .launch
- shell/updater/mod.rs
- Theme
- FocusMove
- Watch
- Phase
- TreeChange

## God Nodes (most connected - your core abstractions)
1. `AppId` - 93 edges
2. `Config` - 92 edges
3. `Rgba` - 82 edges
4. `RgbaImage` - 81 edges
5. `WindowId` - 76 edges
6. `App` - 61 edges
7. `DockItem` - 55 edges
8. `PinnedApp` - 51 edges
9. `Island` - 46 edges
10. `os_error()` - 46 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `TrayPanels`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/shell/tray_panel/mod.rs
- `TrayPanels` --references--> `DeviceWatch`  [INFERRED]
  desktop/src/application/shell/tray_panel/mod.rs → desktop/src/platform/windows/audio_devices/mod.rs
- `TrayPanels` --references--> `WifiWatch`  [INFERRED]
  desktop/src/application/shell/tray_panel/mod.rs → desktop/src/platform/windows/wifi/mod.rs
- `open_uri()` --calls--> `log_err()`  [INFERRED]
  desktop/src/application/shell/tray_panel/mod.rs → desktop/src/application/shell/mod.rs
- `network_rows()` --calls--> `signal_bars()`  [INFERRED]
  desktop/src/presentation/tray_panel_painter/mod.rs → desktop/src/core/tray_panel/mod.rs

## Import Cycles
- 1-file cycle: `desktop/src/platform/windows/audio_devices/mod.rs -> desktop/src/platform/windows/audio_devices/mod.rs`
- 1-file cycle: `desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/system/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/core/command/mod.rs -> desktop/src/core/dock/mod.rs -> desktop/src/core/command/mod.rs`
- 2-file cycle: `desktop/src/config/schema/appearance/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/appearance/mod.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store/mod.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/config/schema/behavior/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/behavior/mod.rs`
- 2-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/appearance/mod.rs -> desktop/src/presentation/control_center/mapping.rs`
- 2-file cycle: `desktop/src/application/shell/icons/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons/mod.rs`
- 2-file cycle: `desktop/src/application/shell/drag/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag/mod.rs`
- 2-file cycle: `desktop/src/icons/normalize/mod.rs -> desktop/src/icons/tile/mod.rs -> desktop/src/icons/normalize/mod.rs`
- 2-file cycle: `desktop/src/application/multi_dock/autohide.rs -> desktop/src/application/multi_dock/mod.rs -> desktop/src/application/multi_dock/autohide.rs`
- 2-file cycle: `desktop/src/config/schema/indicators/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/indicators/mod.rs`
- 3-file cycle: `desktop/src/presentation/control_center/mapping.rs -> desktop/src/presentation/control_center/pages/items/mod.rs -> desktop/src/presentation/control_center/mod.rs -> desktop/src/presentation/control_center/mapping.rs`

## Communities (175 total, 22 thin omitted)

### Community 0 - "os_err"
Cohesion: 0.11
Nodes (12): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+4 more)

### Community 1 - "shell/tray_panel/mod.rs"
Cohesion: 0.10
Nodes (14): only_the_three_segments_have_panels(), OpenPanel, panel_kind(), TrayPanels, close_decisions(), foreground_closes(), PanelKind, Language (+6 more)

### Community 2 - "display/mod.rs"
Cohesion: 0.09
Nodes (17): collect_monitor(), DEFAULT_DPI, foreground_probe(), from_wide(), handles(), id_is_stable_and_ignores_padding(), monitor_id(), monitor_info() (+9 more)

### Community 3 - "[Não publicado][Não publicado]"
Cohesion: 0.33
Nodes (6): Adicionado, Alterado, Changelog — WinMcDock, Corrigido, [Não publicado][Não publicado], Removido

### Community 4 - "wifi/mod.rs"
Cohesion: 0.07
Nodes (18): adapter_present(), Client, CLIENT_VERSION, connect(), connected(), lists_networks_read_only(), network(), networks() (+10 more)

### Community 5 - "shell_keys/mod.rs"
Cohesion: 0.05
Nodes (31): chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), class_of(), decoded(), flyout_event(), flyout_hide_ends_the_watch_only_after_it_was_seen(), FlyoutAnchor (+23 more)

### Community 6 - "Preview"
Cohesion: 0.22
Nodes (7): background(), dismiss(), is_open(), post(), Preview, with_preview(), with_preview_now()

### Community 8 - "input_lang/mod.rs"
Cohesion: 0.12
Nodes (12): current(), display_name(), languages(), layout_name(), lists_installed_languages(), LOCALE_NAME_MAX_LENGTH, LOCALE_SLOCALIZEDDISPLAYNAME, locale_tag() (+4 more)

### Community 9 - "DockWindow"
Cohesion: 0.08
Nodes (22): bounds_must_match_frame(), CLASS_NAME, DockWindow, dpi_comes_from_low_word(), dpi_from_wparam(), input_during_os_call_is_deferred_with_one_flush(), input_inside_callback_is_delivered_after_it_in_order(), lp() (+14 more)

### Community 10 - "render_test.rs"
Cohesion: 0.20
Nodes (4): PAGE_IDS, dock_preview(), Headless, render_pages_headless()

### Community 11 - "tests.rs"
Cohesion: 0.21
Nodes (26): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon() (+18 more)

### Community 12 - "Ctx"
Cohesion: 0.22
Nodes (3): Ctx, volume_bars(), Slot

### Community 13 - "tray_panel_painter/mod.rs"
Cohesion: 0.08
Nodes (33): InputLanguage, devices(), frame_size(), hit_test(), hit_test_maps_rows_and_volume_regions(), ICON_BLUETOOTH, ICON_CHECK, ICON_ETHERNET (+25 more)

### Community 14 - "windows/media/mod.rs"
Cohesion: 0.09
Nodes (27): MediaSnapshot, bind(), Bound, command(), cpu_time(), current_cover(), current_media(), current_session() (+19 more)

### Community 15 - "tray/mod.rs"
Cohesion: 0.04
Nodes (15): ICON_HWND, ICON_RESOURCE_ID, ICON_UID, MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER, MENU_HIDE_DOCK (+7 more)

### Community 16 - "windows/icons/mod.rs"
Cohesion: 0.07
Nodes (25): alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels(), extract(), hicon_to_rgba() (+17 more)

### Community 17 - "multi_dock/mod.rs"
Cohesion: 0.13
Nodes (13): ItemSpec, ItemAnchor, MagnifyKey, Mirror, MirrorAction, Activate, Hover, Menu (+5 more)

### Community 18 - "App"
Cohesion: 0.23
Nodes (5): App, open_uri(), fallback_runs_only_on_failure(), try_or_fallback(), bottom_margin_px()

### Community 19 - "core/dock/mod.rs"
Cohesion: 0.17
Nodes (32): app(), app_names(), SystemControl, duplicate_pins_are_dropped(), exe_pin(), foreground_is_exclusive(), groups(), items_follow_rf002_order() (+24 more)

### Community 20 - "windows/mic/mod.rs"
Cohesion: 0.07
Nodes (32): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), mic_line(), mic_line_names_the_first_app_and_counts_the_rest(), MicActivity, MicApp (+24 more)

### Community 21 - "windows/primary_bar/mod.rs"
Cohesion: 0.08
Nodes (12): auto_hide_releases_and_off_reserves_again(), SETTLE_TIMER, SETTLE_TIMER_MS, strip_step(), StripStep, Nothing, Release, Reserve (+4 more)

### Community 22 - "appbar/mod.rs"
Cohesion: 0.09
Nodes (17): AppBar, appbar_data(), AppBarNotice, FullScreen, Moved, None, callback_message(), MAX_BARS (+9 more)

### Community 23 - "taskbar/mod.rs"
Cohesion: 0.08
Nodes (24): Active, ACTIVE, appbar_data(), CRASH_ORIGINAL, CRASHED, flyout_done(), FLYOUT_HOLDS, format_state() (+16 more)

### Community 24 - "window_manager/mod.rs"
Cohesion: 0.05
Nodes (23): spawn_platform_thread(), app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait() (+15 more)

### Community 25 - "events/mod.rs"
Cohesion: 0.05
Nodes (51): ActionSink, ACTIVATE_MESSAGE, Change, Changed, Created, Destroyed, None, Context (+43 more)

### Community 26 - "last_os_error"
Cohesion: 0.08
Nodes (17): manual_present_key_and_hide(), PanelInput, CaptureLost, Deactivated, Key, Leave, Move, Press (+9 more)

### Community 27 - "tray_panel_window/mod.rs"
Cohesion: 0.04
Nodes (13): APP_ICON_ID, CLASS, DEFAULT_DPI, MK_BUTTONS, WM_FLUSH_INPUT, CLASS, CLASS_NAME, CLASS (+5 more)

### Community 28 - "MonitorTarget"
Cohesion: 0.09
Nodes (26): monitor_target_roundtrips_and_falls_back(), Monitors, MonitorTarget, All, Monitor, Primary, ALL_MONITORS, connect() (+18 more)

### Community 29 - "PanelAction"
Cohesion: 0.16
Nodes (19): c(), device_icon(), knob_ink_reads_on_every_theme_accent(), language_rows(), network(), network_rows(), network_rows_cover_wifi_cable_and_bluetooth(), PanelAction (+11 more)

### Community 30 - "application/island/mod.rs"
Cohesion: 0.09
Nodes (18): ANIM_FRAME, DWELL, either_full_screen_source_hides_the_island(), EQ_FRAME, LEAVE_DELAY, MeterWorker, MIC_SHOW, MORPH (+10 more)

### Community 31 - "launch/mod.rs"
Cohesion: 0.10
Nodes (21): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), amplitudes_follow_the_icon_size(), BOUNCE_PAUSE, curves_stay_subtle_and_in_range() (+13 more)

### Community 32 - "PlatformError"
Cohesion: 0.25
Nodes (9): find(), radio_on(), radio_read_survives_short_lived_threads(), RadioType, Bluetooth, WiFi, reads_radios_read_only(), set_radio() (+1 more)

### Community 33 - "recycle_bin/mod.rs"
Cohesion: 0.08
Nodes (5): empty(), is_full(), open(), reads_state_and_icons(), recycle()

### Community 34 - ".after_start"
Cohesion: 0.19
Nodes (6): App, background(), post(), quit_loop(), stop_platform(), App

### Community 35 - "super"
Cohesion: 0.04
Nodes (29): Accessibility, Behavior, .HIDE_DELAY_MS, .SHOW_DELAY_MS, ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize (+21 more)

### Community 36 - "Requisitos funcionais"
Cohesion: 0.06
Nodes (31): Requisitos funcionais, RF-001 — Dock flutuante, RF-002 — Interface unificada, RF-003 — Ícones reais dos aplicativos, RF-004 — Gerenciamento de aplicativos, RF-005 — Gerenciamento de janelas, RF-006 — Dynamic Magnification, RF-007 — Indicadores de execução (+23 more)

### Community 38 - "solid"
Cohesion: 0.34
Nodes (4): solid(), Ctx, ellipsize(), fade()

### Community 39 - "Decisões de Arquitetura (ADR) — WinMcDock"
Cohesion: 0.08
Nodes (25): ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime, ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`), ADR-003 — Slint como framework de UI e licença do Slint, ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`, ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco, ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local, ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência, ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal (+17 more)

### Community 40 - "audio_devices/mod.rs"
Cohesion: 0.07
Nodes (16): CLSID_POLICY_CONFIG_CLIENT, device_id(), DeviceClient, DeviceClient_Impl, DeviceWatch, enumerator(), friendly_name(), IPolicyConfig (+8 more)

### Community 41 - "windows/updater/mod.rs"
Cohesion: 0.05
Nodes (12): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS, SEND_TIMEOUT_MS, sha256_file() (+4 more)

### Community 42 - "CLAUDE.md — WinMcDock"
Cohesion: 0.11
Nodes (19): 10. Design system, 11. Segurança e privacidade, 12. Dependências, 13. Fluxo de trabalho, 14. Registro de decisões, 15. Orquestração de agentes, 16. Política de alterações na documentação, 17. Nunca faça (guardrails) (+11 more)

### Community 43 - "store/mod.rs"
Cohesion: 0.12
Nodes (29): ConfigError, Io, Serialize, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults(), future_version_loads_known_fields_and_is_preserved_on_save() (+21 more)

### Community 44 - "application/primary_bar/mod.rs"
Cohesion: 0.19
Nodes (15): anchor(), anchor_in(), apply(), auto_hide_releases_and_reserves_the_strip(), each_monitor_anchors_to_its_own_strip(), explorer_restarted(), off_paths_without_a_running_bar_are_noops(), prepare() (+7 more)

### Community 45 - "Island"
Cohesion: 0.14
Nodes (11): apply(), ask_notification_access(), background(), Island, NoticePoller, poll_notices(), post(), set_full_screen() (+3 more)

### Community 46 - "presentation/control_center/mod.rs"
Cohesion: 0.08
Nodes (21): App, apply_language(), ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks, fold() (+13 more)

### Community 48 - "AppId"
Cohesion: 0.15
Nodes (7): windows_changed(), AppId, RunningApp, String, WindowInfo, AppItem, group_running()

### Community 49 - "normalize/mod.rs"
Cohesion: 0.10
Nodes (44): add_hairline(), alpha(), bbox(), bench_normalize_256_to_64(), blit_over(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles() (+36 more)

### Community 50 - "autostart/mod.rs"
Cohesion: 0.14
Nodes (9): builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME, WindowsPlatform (+1 more)

### Community 51 - "PreviewWindow"
Cohesion: 0.07
Nodes (17): BgraFrame, class_of(), cpu_time(), frame(), live_thumbnail_in_layered_popup(), measure_box(), minimized_window_thumbnail_has_content(), PreviewWindow (+9 more)

### Community 52 - "shell/dock/mod.rs"
Cohesion: 0.09
Nodes (11): open(), ANIM_BOUNCE, ANIM_DRAG, SAVE_DELAY, SHIFT_DURATION, LAUNCH_TIMEOUT, Launching, GITHUB_OWNER (+3 more)

### Community 53 - "material.rs"
Cohesion: 0.19
Nodes (5): body(), fill(), halo(), lgrad(), paint_theme_card()

### Community 54 - "os_error"
Cohesion: 0.11
Nodes (8): IslandWindow, manual_level_bars_cost(), pump(), register_class(), Shared, Surface, translate(), wndproc()

### Community 55 - "application/preview/mod.rs"
Cohesion: 0.14
Nodes (11): FADE_FRAME, hover(), Shown, Target, thumb_rects(), App, FADE, FADE_OUT (+3 more)

### Community 56 - "Integração com a Plataforma — WinMcDock"
Cohesion: 0.22
Nodes (9): 1. Matriz de compatibilidade, 2. Capabilities e fallbacks, 3. APIs Windows candidatas, 4. Tecnologias Linux candidatas, 5. Não usar como caminho principal, 6.1 Resultados das PoCs executadas (17/dez/2026), 6. Provas de conceito (PoC-01..PoC-22), Fontes (+1 more)

### Community 57 - "notifications/mod.rs"
Cohesion: 0.12
Nodes (20): access(), ask_notification_access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch, notification_access() (+12 more)

### Community 58 - "general/mod.rs"
Cohesion: 0.16
Nodes (10): pick(), Language, En, PtBr, System, auto_hide_round_trips_and_delays_stay_in_range(), dock_hotkey_round_trips_and_bad_index_keeps_the_value(), GeneralPage (+2 more)

### Community 59 - "update/mod.rs"
Cohesion: 0.10
Nodes (36): check(), ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix() (+28 more)

### Community 60 - "UpdateError"
Cohesion: 0.10
Nodes (19): parse_release(), release_json_parses_with_unknown_fields(), UpdateError, BadReleaseJson, ChecksumMismatch, HttpStatus, Io, NotFound (+11 more)

### Community 61 - "Command"
Cohesion: 0.08
Nodes (24): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+16 more)

### Community 63 - "autohide/mod.rs"
Cohesion: 0.17
Nodes (22): AutoHide, disabling_shows_at_once(), edge_touch_shorter_than_show_delay_does_not_reveal(), full_cycle_with_delays_and_slides(), hidden_at(), holds_keep_it_shown_and_reveal_it(), input(), Inputs (+14 more)

### Community 64 - "shell/mod.rs"
Cohesion: 0.12
Nodes (14): Drag, ANIM_HUD, ANIM_MAGNIFY, App, load_fonts(), run(), start(), Hud (+6 more)

### Community 66 - "dock_painter/mod.rs"
Cohesion: 0.11
Nodes (21): DockPainter, ICON_SIZES_PER_APP, IconEntry, resample(), scaled_icon(), vgrad(), ClockText, DockScene (+13 more)

### Community 67 - "hide_native_taskbar"
Cohesion: 0.17
Nodes (22): appbar_state(), apply(), child_hide_and_wait(), hide_native_taskbar(), hide_trays(), integration_kill_then_repair(), is_visible(), lock_active() (+14 more)

### Community 68 - "drop_target/mod.rs"
Cohesion: 0.08
Nodes (4): APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), rejects_documents_folders_and_empty()

### Community 69 - "preview_painter/mod.rs"
Cohesion: 0.08
Nodes (43): baseline(), c(), CardRects, compact_cards_stack_with_icon_left_and_no_thumbnail_box(), cross(), DARK, disc_icon(), draw_icon() (+35 more)

### Community 70 - "core/tray_panel/mod.rs"
Cohesion: 0.15
Nodes (26): apply_device_change(), bars_cover_the_range(), default_move_follows_windows_not_the_click(), dev(), device_reducer_lists_sorted_and_reports_change(), device_reducer_moves_default_and_ignores_unknown(), DeviceChange, DefaultChanged (+18 more)

### Community 71 - "catalog/mod.rs"
Cohesion: 0.12
Nodes (11): build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw(), real_catalog() (+3 more)

### Community 72 - "cache/mod.rs"
Cohesion: 0.13
Nodes (23): decode(), disk_roundtrip_and_stamp_invalidation(), encode(), EXT, get(), hash_is_stable_and_key_sensitive(), IconCache, IconKey (+15 more)

### Community 74 - "magnify/mod.rs"
Cohesion: 0.20
Nodes (21): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames() (+13 more)

### Community 75 - "view/mod.rs"
Cohesion: 0.07
Nodes (47): app_file(), app_file_and_open_with_targets(), app_item(), AppMenuFacts, bgra_premul_to_rgba(), blank_icon_falls_back_to_the_next_source(), blank_icons_are_detected(), context_menu_model() (+39 more)

### Community 76 - "taskbar_pins/mod.rs"
Cohesion: 0.24
Nodes (18): LaunchTarget, AppUserModelId, Executable, Shortcut, is_file_path(), display_name(), exe_target(), exe_target_for() (+10 more)

### Community 77 - "keyboard/mod.rs"
Cohesion: 0.07
Nodes (28): HK_ENTER, hotkey_combo(), hotkeys_map_to_distinct_combos_and_off_is_none(), IDLE_EXIT, Keyboard, Published, REVEAL_SETTLE, VK_APPS (+20 more)

### Community 78 - "DESIGN.md — WinMcDock"
Cohesion: 0.07
Nodes (27): 10.1 Temas da Dock (galeria, RF-037), 10. Temas, 11. Tipografia, 12. Acessibilidade, 13. Identidade da marca, 14. Paleta e tokens semânticos, 15. Control Center e componentes, 16. Nunca faça (+19 more)

### Community 79 - "ARCHITECTURE — WinMcDock"
Cohesion: 0.06
Nodes (33): 10.1. Abertura de aplicativo, 10.2. Detecção de janelas, 10.3. Pipeline de ícones (ADR-015, Proposta), 10.4. Persistência de configurações, 10.5. Integração com o Windows, 10. Fluxos principais, 11. Tratamento de erros e diagnóstico, 12. Outras decisões estruturais (+25 more)

### Community 80 - "process_stats/mod.rs"
Cohesion: 0.13
Nodes (6): current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 81 - "Host"
Cohesion: 0.18
Nodes (11): create_window(), Extra, Host, PrimaryBarEvent, Extras, Failed, FullScreen, Reserved (+3 more)

### Community 82 - "MenuAction"
Cohesion: 0.10
Nodes (28): click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore, context_menu() (+20 more)

### Community 83 - "DockTokens"
Cohesion: 0.10
Nodes (9): anchor_top(), check(), hide_tooltip(), popup_sits_just_above_the_capsule_or_the_magnified_icon(), rect(), anchor_in_frame(), DockTokens, Metrics (+1 more)

### Community 84 - "pages/windows/mod.rs"
Cohesion: 0.14
Nodes (11): minimize_settings_default_to_scale_without_section(), MinimizeEffect, None, Scale, Windows, windows_defaults_partial_files_and_delay_clamp(), probe_reasons_are_all_translated(), reason_code() (+3 more)

### Community 85 - "Layout"
Cohesion: 0.22
Nodes (5): Content, frame_size(), hit_test(), Layout, Rect

### Community 86 - "old_path"
Cohesion: 0.21
Nodes (19): install(), cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), download_verified(), ensure_writable(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back() (+11 more)

### Community 87 - "island_painter/mod.rs"
Cohesion: 0.10
Nodes (15): load_fonts(), app_label(), c(), format_time(), IslandFonts, IslandMetrics, IslandPainter, IslandPalette (+7 more)

### Community 88 - "process_control/mod.rs"
Cohesion: 0.12
Nodes (7): force_quit(), guard_refuses_self_system_and_shell_hosts(), Handle, may_force_quit(), PROTECTED, real_terminate_child_and_refuse_self(), terminate()

### Community 89 - "animation/motion/mod.rs"
Cohesion: 0.12
Nodes (17): easings_hit_endpoints(), exp_smooth(), exp_smooth_is_step_independent(), lerp(), MagnifyMode, Disabled, Smooth, Snap (+9 more)

### Community 90 - "probe/mod.rs"
Cohesion: 0.09
Nodes (18): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, ensure_com(), BACKDROP_MIN_BUILD, battery_flags() (+10 more)

### Community 91 - "animation/minimize/mod.rs"
Cohesion: 0.17
Nodes (16): Direction, IntoIcon, OutOfIcon, DURATION, FADE_FROM, fit_keeps_the_aspect_and_centres(), Flight, FlightFrame (+8 more)

### Community 92 - "DockItem"
Cohesion: 0.11
Nodes (35): A11yNode, A11yRole, Button, ListItem, app(), app_states_are_spoken(), build_tree(), diff() (+27 more)

### Community 93 - "uia/mod.rs"
Cohesion: 0.10
Nodes (14): attach(), detach(), dock_is_foreground(), Handler, hwnd_of(), Item, on_message(), register_hotkey() (+6 more)

### Community 94 - "pages/animations/mod.rs"
Cohesion: 0.12
Nodes (17): ALL, Animations, LaunchStyle, Bounce, Pulse, Shake, ReduceMotion, FollowSystem (+9 more)

### Community 95 - "tile/mod.rs"
Cohesion: 0.14
Nodes (24): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+16 more)

### Community 96 - "core/media/mod.rs"
Cohesion: 0.53
Nodes (4): debug_hides_text(), position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 97 - "Root_Impl"
Cohesion: 0.10
Nodes (3): Item_Impl, Root_Impl, runtime_id()

### Community 98 - "on_tray_message"
Cohesion: 0.26
Nodes (7): delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), on_tray_message(), remove_tray_icon_on_crash(), show_context_menu(), track()

### Community 100 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 101 - "Documentação do WinMcDock"
Cohesion: 0.25
Nodes (8): Convenções de documentação, Documentação do WinMcDock, Documentos, Ordem de leitura sugerida, Pastas futuras, Referências visuais, Templates, Uma casa por fato

### Community 102 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 103 - "with_app"
Cohesion: 0.15
Nodes (7): App, App, App, with_app(), App, App, App

### Community 104 - "HoverAction"
Cohesion: 0.18
Nodes (13): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+5 more)

### Community 105 - ".command"
Cohesion: 0.14
Nodes (6): App, App, log_err(), open_shell(), open_system_surface(), cursor_pos()

### Community 106 - "Temas da Dock — spec"
Cohesion: 0.09
Nodes (23): 0.1 Diagramas, 0. Constituição, 10. Contrato interno, 11.1 Fluxograma, 11. Fluxo ponta a ponta, 12. Alternativas consideradas, 13. Riscos, 14. Critérios de aceite (+15 more)

### Community 107 - "shell/minimize/mod.rs"
Cohesion: 0.18
Nodes (11): Active, App, HANDOFF, Minimize, physical(), rect_of(), SECTION_INSET, union() (+3 more)

### Community 108 - "PanelKey"
Cohesion: 0.29
Nodes (7): PanelKey, Activate, Down, Escape, Left, Right, Up

### Community 109 - "multi_dock/autohide.rs"
Cohesion: 0.24
Nodes (11): edge_only(), EDGE_PX, frame(), frame_below_the_work_area_is_cropped_to_it(), MultiDock, off_leaves_frame_and_bounds_untouched(), rect(), shown_frame_is_padded_to_the_edge_with_an_invisible_strip() (+3 more)

### Community 110 - "paths/mod.rs"
Cohesion: 0.23
Nodes (15): AFTER_UPDATE_WAIT, Boot, compose(), INSTANCE_NAME, run(), APP_DIR, cache_dir(), cache_dir_follows_config_override() (+7 more)

### Community 111 - ".kick"
Cohesion: 0.13
Nodes (5): App, App, hud_opacity(), hud_timing(), reduced_motion()

### Community 112 - "DockTheme"
Cohesion: 0.10
Nodes (18): Appearance, CornerRadiusMode, Capsule, Fixed, DockTheme, .ALL, Amber, Dew (+10 more)

### Community 113 - "app_windows"
Cohesion: 0.18
Nodes (14): WindowId, window_icon_resource(), app_windows(), ComApartment, existing(), frame_bounds(), hwnd_of(), integration_own_window_lifecycle() (+6 more)

### Community 114 - "Item"
Cohesion: 0.18
Nodes (10): Item, About, CheckUpdates, Header, OpenSettings, Quit, ToggleDock, ToggleTheme (+2 more)

### Community 115 - "launcher/mod.rs"
Cohesion: 0.14
Nodes (3): join_args(), quote_arg(), quoting_follows_commandlinetoargvw_rules()

### Community 117 - "AnimationClock"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 118 - "ThumbOverlay"
Cohesion: 0.12
Nodes (6): register_class(), Thumb, Thumbnails, ThumbOverlay, unregister(), wndproc()

### Community 119 - "Settings"
Cohesion: 0.06
Nodes (23): Settings, peak_icon(), magnify_params(), motion_policy(), Config, close(), default_roundtrip_is_identity(), every_enum_value_roundtrips() (+15 more)

### Community 120 - "pages/appearance/mod.rs"
Cohesion: 0.12
Nodes (19): Rgba, String, idx(), pick(), ACCENT_SWATCHES, BACKGROUND_PRESETS, BRAND_BLUE, color() (+11 more)

### Community 121 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 123 - "launch_error"
Cohesion: 0.22
Nodes (9): integration_open_with_passes_paths(), item_array(), launch_error(), launch_errors_are_typed(), open_with(), Pidl, reveal_in_explorer(), shell_execute() (+1 more)

### Community 124 - "contrast/mod.rs"
Cohesion: 0.14
Nodes (27): ACCENTS, adapt(), all_themes(), alpha_for(), Backdrop, BLACK, brute(), c() (+19 more)

### Community 125 - "shell/icons/mod.rs"
Cohesion: 0.23
Nodes (4): file_stamp(), IconJob, spawn_icon_worker(), DEFAULT_MEMORY_LIMIT_BYTES

### Community 127 - "app_autostart/mod.rs"
Cohesion: 0.14
Nodes (12): command_exe(), is_enabled(), OWN_VALUE, reads_the_program_of_a_run_command(), real_enable_disable_roundtrip(), reg_err(), RUN_KEY, run_values() (+4 more)

### Community 128 - "panic/mod.rs"
Cohesion: 0.22
Nodes (6): CALLS, CLEANUPS, every_panic_runs_cleanups(), install_panic_hook(), register_crash_cleanup(), run_crash_cleanups()

### Community 129 - "RgbaImage"
Cohesion: 0.18
Nodes (3): RgbaImage, Entry, icon()

### Community 131 - "core/drag/mod.rs"
Cohesion: 0.14
Nodes (20): app_of(), drag_dock(), every_pin_drags_to_every_slot_both_ways(), lixeira_and_leaving_unpin_a_pin(), magnified(), rest_center(), running_app_pins_only_inside_the_pinned_zone(), sweep() (+12 more)

### Community 132 - "Preset"
Cohesion: 0.24
Nodes (9): Preset, ClassicFrosted, Minimal, ModernGlass, Solid, PRESETS, PRESETS, c() (+1 more)

### Community 134 - "Notice"
Cohesion: 0.38
Nodes (6): fresh(), fresh_is_the_newest_unseen_and_counts_the_rest(), Notice, notice(), notice_line(), toast_line()

### Community 135 - "logging/mod.rs"
Cohesion: 0.13
Nodes (7): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), RotatingFile

### Community 138 - "SystemControlKind"
Cohesion: 0.25
Nodes (8): SystemControlKind, .ALL, Battery, Language, Microphone, Network, TrayOverflow, Volume

### Community 139 - "instance/mod.rs"
Cohesion: 0.16
Nodes (6): acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 140 - "Landing"
Cohesion: 0.29
Nodes (8): drop_lands_on_bin_pin_or_app_icon(), DropZones, Landing, landing(), Nothing, Open, Pin, Recycle

### Community 141 - "PlatformEvent"
Cohesion: 0.14
Nodes (14): PlatformEvent, ClockTick, DpiChanged, ExplorerRestarted, ForegroundChanged, MonitorsChanged, PowerResumed, RecycleBinChanged (+6 more)

### Community 142 - "application/monitors/mod.rs"
Cohesion: 0.28
Nodes (13): covered_monitor(), full_screen_is_per_monitor_and_sticky(), full_screen_step(), mon(), only_a_window_covering_the_whole_monitor_is_full_screen(), perf_sample(), picks_choice_then_primary_then_first(), rect() (+5 more)

### Community 143 - "IslandButton"
Cohesion: 0.25
Nodes (8): send_command(), BUTTONS, IslandButton, Next, OpenNotice, PlayPause, Previous, ViewAll

### Community 144 - "RowKind"
Cohesion: 0.25
Nodes (8): RowKind, Choice, Link, Note, Section, Toggle, Volume, Wifi

### Community 145 - "DropInput"
Cohesion: 0.29
Nodes (6): DropInput, Drop, Leave, Open, Over, Recycle

### Community 146 - "IDataObject"
Cohesion: 0.53
Nodes (4): all_files(), file_paths(), pinnable(), shell_items()

### Community 147 - "PinnedApp"
Cohesion: 0.32
Nodes (10): launched_by(), PinnedApp, add_pin(), move_pin(), names(), pin(), pins_add_at_end_once(), pins_move_within_bounds_only() (+2 more)

### Community 149 - "tokens/mod.rs"
Cohesion: 0.15
Nodes (18): c(), hud_fits_in_the_headroom_without_magnification(), named_theme_fixes_its_look_and_overrides_apply(), palette(), scaling_multiplies_lengths_only(), shadow_reach_is_within_six_dip(), standard_theme_is_the_preset_as_before(), themes_and_overrides() (+10 more)

### Community 150 - "Ctx"
Cohesion: 0.29
Nodes (4): Ctx, PanelPalette, PanelScene, TrayPanelPainter

### Community 151 - "items/mod.rs"
Cohesion: 0.16
Nodes (6): to_image(), connect(), connect(), pin_target_text(), pin_target_text_per_kind(), Shared

### Community 153 - "PreviewHit"
Cohesion: 0.19
Nodes (11): hit_test(), is_media_source(), media_source_matches_aumid_or_exe_name(), MediaButton, Next, PlayPause, Previous, PreviewHit (+3 more)

### Community 154 - "keyboard/contrast.rs"
Cohesion: 0.47
Nodes (8): a11y_tokens(), apply(), faint_accent_ring_uses_the_contrast_outline(), high_contrast_palette_is_system_colours_and_opaque(), ring_contrast(), high_contrast_colors(), SystemColors, Palette

### Community 155 - "NavKey"
Cohesion: 0.22
Nodes (9): NAV_KEYS, NavKey, Activate, End, Home, Leave, Left, Menu (+1 more)

### Community 156 - "SystemSurface"
Cohesion: 0.22
Nodes (8): SystemSurface, Bluetooth, InputSwitcher, NetworkSettings, QuickSettings, SoundOutput, SoundSettings, VolumeMixer

### Community 157 - "PRD — WinMcDock"
Cohesion: 0.22
Nodes (9): Backlog priorizado para a primeira implementação desktop (Fase 1), Fluxos principais, Fora de escopo e backlog, Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026), Personas, PRD — WinMcDock, Requisitos não funcionais, Roadmap (+1 more)

### Community 158 - "monitors/autohide.rs"
Cohesion: 0.29
Nodes (4): SLIDE, ANIM_AUTOHIDE, AutoHideGlue, HOLD_RECHECK

### Community 159 - "TrayMenuState"
Cohesion: 0.39
Nodes (5): build_menu(), native_menu_has_layout_flags(), show_menu(), SHOWN, TrayMenuState

### Community 160 - "node"
Cohesion: 0.33
Nodes (7): A11yAction, Focus, Hotkey, Invoke, node(), not_available(), send()

### Community 161 - ".tray_anchor"
Cohesion: 0.29
Nodes (3): chevron_anchor_is_in_screen_coordinates(), screen_x(), cursor_pos()

### Community 162 - "app/mod.rs"
Cohesion: 0.43
Nodes (4): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), serde_roundtrip_is_identity(), window_debug_redacts_title()

### Community 163 - "TrayAction"
Cohesion: 0.33
Nodes (6): TrayAction, Command, ContextMenuPick, SetAutostart, ShowAbout, ToggleTheme

### Community 166 - ".launch"
Cohesion: 0.50
Nodes (3): activate_aumid(), integration_launch_paths(), WindowsPlatform

### Community 168 - "Theme"
Cohesion: 0.40
Nodes (5): Theme, Dark, Light, System, THEMES

### Community 169 - "FocusMove"
Cohesion: 0.40
Nodes (5): FocusMove, First, Last, Next, Previous

### Community 171 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Dwelling, Grace, Idle, Open

### Community 172 - "TreeChange"
Cohesion: 0.50
Nodes (4): TreeChange, None, Structure, Values

## Knowledge Gaps
- **292 isolated node(s):** `Volume`, `Network`, `Language`, `Listed`, `None` (+287 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1192 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppId` connect `AppId` to `core/drag/mod.rs`, `render_test.rs`, `Landing`, `Ctx`, `windows/icons/mod.rs`, `DropInput`, `PinnedApp`, `core/dock/mod.rs`, `items/mod.rs`, `window_manager/mod.rs`, `PreviewHit`, `events/mod.rs`, `app/mod.rs`, `store/mod.rs`, `presentation/control_center/mod.rs`, `shell/dock/mod.rs`, `application/preview/mod.rs`, `Command`, `shell/mod.rs`, `dock_painter/mod.rs`, `drop_target/mod.rs`, `preview_painter/mod.rs`, `catalog/mod.rs`, `view/mod.rs`, `taskbar_pins/mod.rs`, `keyboard/mod.rs`, `MenuAction`, `DockItem`, `with_app`, `.command`, `.kick`, `DockState`, `shell/icons/mod.rs`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Config` (e.g. with `Appearance` and `SystemItems`) actually correct?**
  _`Config` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Volume`, `Network`, `Language` to the rest of the system?**
  _292 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `os_err` be split into smaller, more focused modules?**
  _Cohesion score 0.10526315789473684 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Settings` to `render_test.rs`, `multi_dock/mod.rs`, `PinnedApp`, `items/mod.rs`, `MonitorTarget`, `application/island/mod.rs`, `.after_start`, `super`, `store/mod.rs`, `Island`, `presentation/control_center/mod.rs`, `shell/dock/mod.rs`, `general/mod.rs`, `shell/mod.rs`, `view/mod.rs`, `DockTokens`, `pages/windows/mod.rs`, `pages/animations/mod.rs`, `with_app`, `paths/mod.rs`, `.kick`, `DockTheme`, `pages/appearance/mod.rs`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `Rgba` (e.g. with `.fill_rrect()` and `.stroke_rrect()`) actually correct?**
  _`Rgba` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell/tray_panel/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10461538461538461 - nodes in this community are weakly interconnected._