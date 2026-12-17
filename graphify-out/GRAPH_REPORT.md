# Graph Report - WinMcDock  (2026-12-17)

## Corpus Check
- 189 files · ~227,785 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: .slint 16, (none) 3, .ico 1)

## Summary
- 4094 nodes · 10331 edges · 159 communities (141 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 563 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `10513bbe`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- os_err
- launcher/mod.rs
- display/mod.rs
- [Não publicado][Não publicado]
- wifi/mod.rs
- shell_keys/mod.rs
- application/preview/mod.rs
- animation/motion/mod.rs
- input_lang/mod.rs
- DockWindow
- render_test.rs
- tests.rs
- shell/mod.rs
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
- autostart/mod.rs
- application/island/mod.rs
- launch/mod.rs
- PlatformError
- recycle_bin/mod.rs
- Host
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
- PlatformEvent
- normalize/mod.rs
- windows/primary_bar/mod.rs
- PreviewWindow
- shell/system/mod.rs
- dock_painter/mod.rs
- os_error
- Rgba
- Integração com a Plataforma — WinMcDock
- notifications/mod.rs
- general/mod.rs
- update/mod.rs
- UpdateError
- Command
- BgraFrame
- .kick
- winmcdock
- shell/icons/mod.rs
- magnify/mod.rs
- drop_target/mod.rs
- preview_painter/mod.rs
- core/tray_panel/mod.rs
- catalog/mod.rs
- cache/mod.rs
- PCWSTR
- shell/tray_panel/mod.rs
- view/mod.rs
- taskbar_pins/mod.rs
- keyboard/mod.rs
- DESIGN.md — WinMcDock
- ARCHITECTURE — WinMcDock
- process_stats/mod.rs
- Preview
- MenuAction
- solid
- pages/windows/mod.rs
- IslandButton
- old_path
- shell/dock/mod.rs
- Magnifier
- shell/drag/mod.rs
- probe/mod.rs
- run
- DockItem
- uia/mod.rs
- HoverAction
- tile/mod.rs
- MediaSnapshot
- Root_Impl
- on_tray_message
- .keyboard_leave
- Ev
- PreviewHit
- Version
- .menu_picked
- pages/animations/mod.rs
- .autohide_update
- PrimaryBar
- shell/minimize/mod.rs
- Row
- Notice
- paths/mod.rs
- App
- core/mic/mod.rs
- app_windows
- Item
- .on_callback
- desktop/mod.rs
- .DragEnter
- ThumbOverlay
- Settings
- pages/appearance/mod.rs
- LevelBars
- OpenTarget
- TrayMenuState
- DockTokens
- PCWSTR
- PRD — WinMcDock
- app_autostart/mod.rs
- Layout
- SystemSurface
- 10. Fluxos principais
- AppId
- paint
- diff
- process_control/mod.rs
- logging/mod.rs
- animation/minimize/mod.rs
- instance/mod.rs
- MicActivity
- TrayAction
- application/monitors/mod.rs
- PremulImage
- AnimationClock
- DockState
- PinnedApp
- state
- PanelKey
- pathbuf
- PCWSTR
- node
- with_app
- DropInput

## God Nodes (most connected - your core abstractions)
1. `AppId` - 93 edges
2. `Config` - 86 edges
3. `RgbaImage` - 79 edges
4. `WindowId` - 74 edges
5. `Rgba` - 63 edges
6. `App` - 61 edges
7. `DockItem` - 55 edges
8. `PinnedApp` - 51 edges
9. `os_error()` - 47 edges
10. `Island` - 46 edges

## Surprising Connections (you probably didn't know these)
- `Published` --references--> `AppId`  [INFERRED]
  desktop/src/application/shell/keyboard/mod.rs → desktop/src/core/app/mod.rs
- `App` --references--> `Keyboard`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/shell/keyboard/mod.rs
- `App` --references--> `VolumeWatch`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/platform/windows/audio/mod.rs
- `App` --references--> `AutoHideGlue`  [INFERRED]
  desktop/src/application/shell/mod.rs → desktop/src/application/shell/monitors/autohide.rs
- `Config` --references--> `SystemItems`  [INFERRED]
  desktop/src/config/schema/mod.rs → desktop/src/config/schema/system_items/mod.rs

## Import Cycles
- 1-file cycle: `desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/system/mod.rs`
- 1-file cycle: `desktop/src/platform/windows/audio_devices/mod.rs -> desktop/src/platform/windows/audio_devices/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/motion/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/system/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/application/shell/mod.rs -> desktop/src/application/shell/preview/mod.rs -> desktop/src/application/shell/mod.rs`
- 2-file cycle: `desktop/src/core/command/mod.rs -> desktop/src/core/dock/mod.rs -> desktop/src/core/command/mod.rs`
- 2-file cycle: `desktop/src/config/mod.rs -> desktop/src/config/store/mod.rs -> desktop/src/config/mod.rs`
- 2-file cycle: `desktop/src/application/shell/icons/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/icons/mod.rs`
- 2-file cycle: `desktop/src/config/schema/behavior/mod.rs -> desktop/src/config/schema/mod.rs -> desktop/src/config/schema/behavior/mod.rs`
- 2-file cycle: `desktop/src/icons/normalize/mod.rs -> desktop/src/icons/tile/mod.rs -> desktop/src/icons/normalize/mod.rs`
- 2-file cycle: `desktop/src/application/shell/drag/mod.rs -> desktop/src/application/shell/mod.rs -> desktop/src/application/shell/drag/mod.rs`
- 2-file cycle: `desktop/src/application/multi_dock/autohide.rs -> desktop/src/application/multi_dock/mod.rs -> desktop/src/application/multi_dock/autohide.rs`

## Communities (159 total, 18 thin omitted)

### Community 0 - "os_err"
Cohesion: 0.12
Nodes (12): clamp_level(), clamps_level(), default_endpoint(), endpoint_volume(), PeakMeter, real_volume_change_and_callback(), VolumeCallback, VolumeCallback_Impl (+4 more)

### Community 1 - "launcher/mod.rs"
Cohesion: 0.10
Nodes (15): activate_aumid(), integration_launch_paths(), integration_open_with_passes_paths(), item_array(), join_args(), launch_error(), launch_errors_are_typed(), open_with() (+7 more)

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
Nodes (30): chord(), CHORD_GAP, chords_press_in_order_and_release_in_reverse(), class_of(), decoded(), flyout_event(), flyout_hide_ends_the_watch_only_after_it_was_seen(), FlyoutAnchor (+22 more)

### Community 6 - "application/preview/mod.rs"
Cohesion: 0.10
Nodes (15): FADE_FRAME, hover(), is_open(), Shown, Target, thumb_rects(), with_preview_now(), App (+7 more)

### Community 7 - "animation/motion/mod.rs"
Cohesion: 0.13
Nodes (16): easings_hit_endpoints(), exp_smooth(), exp_smooth_is_step_independent(), lerp(), MagnifyMode, Disabled, Smooth, Snap (+8 more)

### Community 8 - "input_lang/mod.rs"
Cohesion: 0.11
Nodes (13): InputLanguage, current(), display_name(), languages(), layout_name(), lists_installed_languages(), LOCALE_NAME_MAX_LENGTH, LOCALE_SLOCALIZEDDISPLAYNAME (+5 more)

### Community 9 - "DockWindow"
Cohesion: 0.08
Nodes (21): bounds_must_match_frame(), CLASS_NAME, DockWindow, dpi_comes_from_low_word(), dpi_from_wparam(), input_during_os_call_is_deferred_with_one_flush(), input_inside_callback_is_delivered_after_it_in_order(), lp() (+13 more)

### Community 10 - "render_test.rs"
Cohesion: 0.20
Nodes (3): dock_preview(), Headless, render_pages_headless()

### Community 11 - "tests.rs"
Cohesion: 0.21
Nodes (25): all_supported(), backings_reach_contrast_in_the_painted_frame(), CONTRAST_WALLS, crc32(), fonts(), frame_has_preferred_size(), hit_test_finds_item_and_capsule(), icon() (+17 more)

### Community 12 - "shell/mod.rs"
Cohesion: 0.15
Nodes (14): Drag, ANIM_MAGNIFY, App, load_fonts(), run(), start(), with_app(), hide_tooltip() (+6 more)

### Community 13 - "tray_panel_painter/mod.rs"
Cohesion: 0.06
Nodes (61): NetworkStatus, c(), device_icon(), devices(), frame_size(), hit_test(), hit_test_maps_rows_and_volume_regions(), ICON_BLUETOOTH (+53 more)

### Community 14 - "windows/media/mod.rs"
Cohesion: 0.09
Nodes (27): MediaSnapshot, bind(), Bound, command(), cpu_time(), current_cover(), current_media(), current_session() (+19 more)

### Community 15 - "tray/mod.rs"
Cohesion: 0.04
Nodes (15): ICON_HWND, ICON_RESOURCE_ID, ICON_UID, MENU_ABOUT, MENU_AUTOSTART, MENU_CHECK_UPDATES, MENU_HEADER, MENU_HIDE_DOCK (+7 more)

### Community 16 - "windows/icons/mod.rs"
Cohesion: 0.06
Nodes (27): App, RgbaImage, alpha_stats(), apps_folder(), bgra_to_straight_rgba(), Bitmap, classifies_ids(), dib_pixels() (+19 more)

### Community 17 - "multi_dock/mod.rs"
Cohesion: 0.12
Nodes (13): ItemSpec, MotionPolicy, ItemAnchor, MagnifyKey, Mirror, MirrorAction, Activate, Hover (+5 more)

### Community 18 - "App"
Cohesion: 0.17
Nodes (8): background(), post(), App, open_uri(), App, fallback_runs_only_on_failure(), try_or_fallback(), cursor_pos()

### Community 19 - "core/dock/mod.rs"
Cohesion: 0.14
Nodes (33): app(), app_names(), App, SystemControl, duplicate_pins_are_dropped(), exe_pin(), foreground_is_exclusive(), groups() (+25 more)

### Community 20 - "windows/mic/mod.rs"
Cohesion: 0.10
Nodes (11): active_app(), cpu_time(), exe_description_from_version_resource(), file_description(), mic_activity_capability(), process_image_path(), real_mic_snapshot_and_idle_cost(), Registrations (+3 more)

### Community 21 - "application/primary_bar/mod.rs"
Cohesion: 0.17
Nodes (15): anchor(), anchor_in(), apply(), auto_hide_releases_and_reserves_the_strip(), each_monitor_anchors_to_its_own_strip(), off_paths_without_a_running_bar_are_noops(), prepare(), record() (+7 more)

### Community 22 - "appbar/mod.rs"
Cohesion: 0.09
Nodes (11): AppBar, appbar_data(), callback_message(), MAX_BARS, monitor_rect(), rect_conversion_clamps_inverted(), REGISTERED, remove_appbar_now() (+3 more)

### Community 23 - "taskbar/mod.rs"
Cohesion: 0.08
Nodes (40): CALLS, CLEANUPS, every_panic_runs_cleanups(), install_panic_hook(), register_crash_cleanup(), run_crash_cleanups(), Active, ACTIVE (+32 more)

### Community 24 - "window_manager/mod.rs"
Cohesion: 0.06
Nodes (20): app_id_from(), app_traits(), aumid_wins_over_executable_path(), collect_window(), empty_aumid_falls_back_to_path_and_none_without_both(), filter_accepts_plain_top_level_window(), filter_rejects_each_non_app_trait(), GetApplicationUserModelId() (+12 more)

### Community 25 - "events/mod.rs"
Cohesion: 0.07
Nodes (30): ACTIVATE_MESSAGE, diff_tracks_create_change_destroy(), drain_commands(), emit(), emit_action(), emit_snapshot(), exclude_pid(), group_running_keeps_first_seen_order() (+22 more)

### Community 26 - "last_os_error"
Cohesion: 0.08
Nodes (18): manual_present_key_and_hide(), PanelInput, CaptureLost, Deactivated, Key, Leave, Move, Press (+10 more)

### Community 27 - "tray_panel_window/mod.rs"
Cohesion: 0.04
Nodes (13): APP_ICON_ID, CLASS, DEFAULT_DPI, MK_BUTTONS, WM_FLUSH_INPUT, CLASS, CLASS_NAME, CLASS (+5 more)

### Community 28 - "live/mod.rs"
Cohesion: 0.10
Nodes (25): monitor_target_roundtrips_and_falls_back(), MonitorTarget, All, Monitor, Primary, ALL_MONITORS, connect(), cores() (+17 more)

### Community 29 - "autostart/mod.rs"
Cohesion: 0.14
Nodes (9): builds_quoted_value_with_nul(), real_enable_disable_roundtrip(), reg_err(), reg_sz_bytes(), RUN_KEY, run_value(), VALUE_NAME, WindowsPlatform (+1 more)

### Community 30 - "application/island/mod.rs"
Cohesion: 0.08
Nodes (19): ANIM_FRAME, ask_notification_access(), DWELL, either_full_screen_source_hides_the_island(), EQ_FRAME, LEAVE_DELAY, MeterWorker, MIC_SHOW (+11 more)

### Community 31 - "launch/mod.rs"
Cohesion: 0.10
Nodes (21): attention_never_finishes_and_repeats(), Bounce, BounceParams, launch_terminates_and_stays_in_range(), ms(), amplitudes_follow_the_icon_size(), BOUNCE_PAUSE, curves_stay_subtle_and_in_range() (+13 more)

### Community 32 - "PlatformError"
Cohesion: 0.26
Nodes (8): find(), radio_on(), RadioType, Bluetooth, WiFi, reads_radios_read_only(), set_radio(), ensure_com()

### Community 33 - "recycle_bin/mod.rs"
Cohesion: 0.08
Nodes (8): empty(), icon(), is_full(), open(), reads_state_and_icons(), recycle(), Watch, os_error()

### Community 34 - "Host"
Cohesion: 0.19
Nodes (9): Extra, Host, PrimaryBarEvent, Extras, Failed, FullScreen, Reserved, with_host() (+1 more)

### Community 35 - "super"
Cohesion: 0.06
Nodes (15): rgba_roundtrip_and_validation(), ControlCenter, .DEFAULT_WINDOW_SIZE, .MIN_WINDOW_SIZE, DipSize, Icons, IconStyle, Native (+7 more)

### Community 36 - "Requisitos funcionais"
Cohesion: 0.07
Nodes (30): Requisitos funcionais, RF-001 — Dock flutuante, RF-002 — Interface unificada, RF-003 — Ícones reais dos aplicativos, RF-004 — Gerenciamento de aplicativos, RF-005 — Gerenciamento de janelas, RF-006 — Dynamic Magnification, RF-007 — Indicadores de execução (+22 more)

### Community 38 - "island_painter/mod.rs"
Cohesion: 0.09
Nodes (15): load_fonts(), app_label(), c(), format_time(), IslandFonts, IslandMetrics, IslandPainter, IslandPalette (+7 more)

### Community 39 - "Decisões de Arquitetura (ADR) — WinMcDock"
Cohesion: 0.08
Nodes (25): ADR-001 — Aplicação nativa multiplataforma em Rust (Windows primeiro, Linux planejado); sem web runtime, ADR-002 — Monólito modular: um processo, um crate em `desktop/` (lib + bin `windock`), ADR-003 — Slint como framework de UI e licença do Slint, ADR-004 — Camada de abstração de plataforma (`platform/`) com capacidades; adapter Windows via `windows` (windows-rs); `cfg(target_os)` e `unsafe` só em `platform/`, ADR-005 — Persistência em JSON versionado (serde_json), gravação atômica + backup; sem banco, ADR-006 — Observabilidade local com `tracing`; sem telemetria; log rotativo local, ADR-007 — Arquitetura orientada a eventos e renderização sob demanda; sem polling de alta frequência, ADR-008 — Material de vidro: backdrop do DWM documentado + fallback; nada de API não documentada como caminho principal (+17 more)

### Community 40 - "audio_devices/mod.rs"
Cohesion: 0.10
Nodes (13): CLSID_POLICY_CONFIG_CLIENT, device_id(), DeviceClient, DeviceWatch, enumerator(), friendly_name(), lists_outputs_read_only(), output_devices() (+5 more)

### Community 41 - "windows/updater/mod.rs"
Cohesion: 0.06
Nodes (9): CHUNK, CONNECT_TIMEOUT_MS, HashObject, hex(), RECEIVE_TIMEOUT_MS, RESOLVE_TIMEOUT_MS, SEND_TIMEOUT_MS, sha256_file() (+1 more)

### Community 42 - "CLAUDE.md — WinMcDock"
Cohesion: 0.11
Nodes (19): 10. Design system, 11. Segurança e privacidade, 12. Dependências, 13. Fluxo de trabalho, 14. Registro de decisões, 15. Orquestração de agentes, 16. Política de alterações na documentação, 17. Nunca faça (guardrails) (+11 more)

### Community 43 - "store/mod.rs"
Cohesion: 0.11
Nodes (31): ConfigError, Io, Serialize, SCHEMA_VERSION, BACKUP_NAME, corrupt_file_falls_back_to_backup_and_is_preserved(), corrupt_file_without_backup_gives_defaults(), defaults() (+23 more)

### Community 45 - "Island"
Cohesion: 0.16
Nodes (8): apply(), background(), Island, post(), set_full_screen(), start_mic_watch(), start_watch(), with_island()

### Community 46 - "presentation/control_center/mod.rs"
Cohesion: 0.10
Nodes (14): apply_language(), ControlCenter, ControlCenterError, Create, Show, ControlCenterHooks, fold(), matches_query() (+6 more)

### Community 48 - "PlatformEvent"
Cohesion: 0.14
Nodes (14): PlatformEvent, ClockTick, DpiChanged, ExplorerRestarted, ForegroundChanged, MonitorsChanged, PowerResumed, RecycleBinChanged (+6 more)

### Community 49 - "normalize/mod.rs"
Cohesion: 0.11
Nodes (40): add_hairline(), alpha(), bbox(), bench_normalize_256_to_64(), blit_over(), crop(), DEFAULT_TILE_COLORS, dump_real_rounded_tiles() (+32 more)

### Community 50 - "windows/primary_bar/mod.rs"
Cohesion: 0.09
Nodes (12): auto_hide_releases_and_off_reserves_again(), SETTLE_TIMER, SETTLE_TIMER_MS, strip_step(), StripStep, Nothing, Release, Reserve (+4 more)

### Community 51 - "PreviewWindow"
Cohesion: 0.09
Nodes (12): class_of(), cpu_time(), live_thumbnail_in_layered_popup(), PreviewWindow, pump_for(), register_class(), Shared, Surface (+4 more)

### Community 52 - "shell/system/mod.rs"
Cohesion: 0.16
Nodes (7): SLIDE, ANIM_HUD, ANIM_AUTOHIDE, AutoHideGlue, HOLD_RECHECK, chevron_anchor_is_in_screen_coordinates(), screen_x()

### Community 53 - "dock_painter/mod.rs"
Cohesion: 0.07
Nodes (25): pointer_maps_to_the_item_the_painter_hits(), Ctx, DockPainter, ICON_SIZES_PER_APP, IconEntry, resample(), scaled_icon(), vgrad() (+17 more)

### Community 54 - "os_error"
Cohesion: 0.11
Nodes (9): IslandWindow, manual_level_bars_cost(), pump(), register_class(), Shared, Surface, translate(), wndproc() (+1 more)

### Community 55 - "Rgba"
Cohesion: 0.14
Nodes (25): Rgba, String, adapt(), alpha_for(), Backdrop, BLACK, brute(), c() (+17 more)

### Community 56 - "Integração com a Plataforma — WinMcDock"
Cohesion: 0.22
Nodes (9): 1. Matriz de compatibilidade, 2. Capabilities e fallbacks, 3. APIs Windows candidatas, 4. Tecnologias Linux candidatas, 5. Não usar como caminho principal, 6.1 Resultados das PoCs executadas (17/dez/2026), 6. Provas de conceito (PoC-01..PoC-22), Fontes (+1 more)

### Community 57 - "notifications/mod.rs"
Cohesion: 0.12
Nodes (20): access(), ask_notification_access(), describe(), full_screen_busy(), listener(), listener_raw(), NoticeWatch, notification_access() (+12 more)

### Community 58 - "general/mod.rs"
Cohesion: 0.10
Nodes (18): Accessibility, DockHotkey, CtrlAltD, CtrlF3, Off, WinShiftD, Behavior, .HIDE_DELAY_MS (+10 more)

### Community 59 - "update/mod.rs"
Cohesion: 0.12
Nodes (31): check(), ABC, after_update_arg(), AFTER_UPDATE_FLAG, after_update_flag_roundtrips(), after_update_pid(), asset(), download_prefix() (+23 more)

### Community 60 - "UpdateError"
Cohesion: 0.08
Nodes (29): install(), expected_sha256(), parse_hex32(), parse_release(), release_json_parses_with_unknown_fields(), sums_accept_text_and_binary_mode_and_any_case(), sums_refuse_missing_malformed_and_duplicate_lines(), UpdateError (+21 more)

### Community 61 - "Command"
Cohesion: 0.08
Nodes (24): Command, CloseWindow, CycleWindows, EmptyRecycleBin, FocusApp, LaunchApp, MinimizeWindow, OpenControlCenter (+16 more)

### Community 63 - "BgraFrame"
Cohesion: 0.07
Nodes (34): AutoHide, disabling_shows_at_once(), edge_touch_shorter_than_show_delay_does_not_reveal(), full_cycle_with_delays_and_slides(), hidden_at(), holds_keep_it_shown_and_reveal_it(), input(), Inputs (+26 more)

### Community 64 - ".kick"
Cohesion: 0.19
Nodes (3): App, pin_for_running(), running_pins_keep_identity_and_pick_a_launchable_target()

### Community 66 - "shell/icons/mod.rs"
Cohesion: 0.18
Nodes (8): file_stamp(), IconJob, spawn_icon_worker(), LaunchTarget, AppUserModelId, Executable, Shortcut, DEFAULT_MEMORY_LIMIT_BYTES

### Community 67 - "magnify/mod.rs"
Cohesion: 0.36
Nodes (15): bench_tick_layout_30_items(), converges_for_any_dt(), dock_grows_to_both_sides(), EPS, grow_only_ignores_non_magnifiable_items(), hit_test_is_stable_visual_follows_magnification(), idle_with_pointer_held_stops_requesting_frames(), independent_of_frame_rate() (+7 more)

### Community 68 - "drop_target/mod.rs"
Cohesion: 0.08
Nodes (16): all_files(), APPS_FOLDER_PREFIX, classifies_exe_lnk_and_apps_folder(), classify(), drop_lands_on_bin_pin_or_app_icon(), DropZones, file_paths(), Landing (+8 more)

### Community 69 - "preview_painter/mod.rs"
Cohesion: 0.10
Nodes (29): c(), compact_cards_stack_with_icon_left_and_no_thumbnail_box(), DARK, disc_icon(), DWELL, fade_alpha(), fade_rises_in_and_falls_out(), FALLBACK_SOURCE (+21 more)

### Community 70 - "core/tray_panel/mod.rs"
Cohesion: 0.15
Nodes (25): apply_device_change(), bars_cover_the_range(), default_move_follows_windows_not_the_click(), dev(), device_reducer_lists_sorted_and_reports_change(), device_reducer_moves_default_and_ignores_unknown(), DeviceChange, DefaultChanged (+17 more)

### Community 71 - "catalog/mod.rs"
Cohesion: 0.11
Nodes (11): build_entries(), classifies_and_dedups(), display_name(), entry(), known_folder_exe(), known_folder_non_exe_stays_aumid(), raw(), real_catalog() (+3 more)

### Community 72 - "cache/mod.rs"
Cohesion: 0.12
Nodes (24): decode(), disk_roundtrip_and_stamp_invalidation(), encode(), Entry, EXT, get(), hash_is_stable_and_key_sensitive(), IconCache (+16 more)

### Community 74 - "shell/tray_panel/mod.rs"
Cohesion: 0.10
Nodes (15): only_the_three_segments_have_panels(), OpenPanel, panel_kind(), TrayPanels, close_decisions(), foreground_closes(), PanelKind, Language (+7 more)

### Community 75 - "view/mod.rs"
Cohesion: 0.08
Nodes (38): app_of(), blank_icon_falls_back_to_the_next_source(), blank_icons_are_detected(), default_pins(), default_pins_pick_by_identity_in_order(), drag_dock(), entry(), every_pin_drags_to_every_slot_both_ways() (+30 more)

### Community 76 - "taskbar_pins/mod.rs"
Cohesion: 0.16
Nodes (14): is_file_path(), display_name(), exe_target(), exe_target_for(), exe_targets_by_aumid(), EXPLORER_AUMID, Link, link() (+6 more)

### Community 77 - "keyboard/mod.rs"
Cohesion: 0.06
Nodes (30): HK_ENTER, hotkey_combo(), hotkeys_map_to_distinct_combos_and_off_is_none(), IDLE_EXIT, Keyboard, NAV_KEYS, NavKey, Activate (+22 more)

### Community 78 - "DESIGN.md — WinMcDock"
Cohesion: 0.08
Nodes (26): 10. Temas, 11. Tipografia, 12. Acessibilidade, 13. Identidade da marca, 14. Paleta e tokens semânticos, 15. Control Center e componentes, 16. Nunca faça, 17. Ilha (+18 more)

### Community 79 - "ARCHITECTURE — WinMcDock"
Cohesion: 0.07
Nodes (27): 11. Tratamento de erros e diagnóstico, 12. Outras decisões estruturais, 13. Riscos arquiteturais, 14. Decisões-chave, 15. Evolução, 1. Visão geral, 2. Contexto do sistema, 3.1. Responsabilidades, permissões e dependências (+19 more)

### Community 80 - "process_stats/mod.rs"
Cohesion: 0.12
Nodes (6): current(), filetime(), filetime_is_100ns_units(), ProcessStats, reads_own_numbers(), thread_count()

### Community 81 - "Preview"
Cohesion: 0.28
Nodes (5): background(), dismiss(), post(), Preview, with_preview()

### Community 82 - "MenuAction"
Cohesion: 0.08
Nodes (34): app_item(), click_action(), click_decision_follows_the_taskbar(), ClickAction, Focus, Launch, Minimize, Restore (+26 more)

### Community 83 - "solid"
Cohesion: 0.23
Nodes (6): solid(), Ctx, ellipsize(), fade(), Layout, Rect

### Community 84 - "pages/windows/mod.rs"
Cohesion: 0.13
Nodes (13): IndicatorStyle, Dot, Line, minimize_settings_default_to_scale_without_section(), MinimizeEffect, None, Scale, Windows (+5 more)

### Community 85 - "IslandButton"
Cohesion: 0.13
Nodes (13): send_command(), BUTTONS, Content, frame_size(), hit_test(), IslandButton, Next, OpenNotice (+5 more)

### Community 86 - "old_path"
Cohesion: 0.20
Nodes (17): cleanup_after_update(), cleanup_removes_leftovers_and_tolerates_absence(), install_and_relaunch(), old_path(), relaunch_that_cannot_start_rolls_back(), roll_back(), running_exe_can_be_swapped_and_rolled_back(), sibling() (+9 more)

### Community 87 - "shell/dock/mod.rs"
Cohesion: 0.15
Nodes (8): ANIM_BOUNCE, SAVE_DELAY, LAUNCH_TIMEOUT, Launching, tray_chevron(), Updater, WindowsPlatform, foreground_among()

### Community 88 - "Magnifier"
Cohesion: 0.25
Nodes (6): grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place(), largest_icon_is_the_one_under_the_pointer(), Layout, Magnifier, MagnifyParams, max_at_center_one_outside_radius_and_symmetric()

### Community 89 - "shell/drag/mod.rs"
Cohesion: 0.15
Nodes (5): open(), ANIM_DRAG, SHIFT_DURATION, GITHUB_OWNER, GITHUB_REPO

### Community 90 - "probe/mod.rs"
Cohesion: 0.09
Nodes (17): Capabilities, CapabilityLevel, Degraded, Supported, Unavailable, BACKDROP_MIN_BUILD, battery_flags(), battery_from_flag() (+9 more)

### Community 91 - "run"
Cohesion: 0.16
Nodes (15): ActionSink, Context, create_window(), install_hooks(), PlatformCommand, SetTray, ShowMenu, PlatformThread (+7 more)

### Community 92 - "DockItem"
Cohesion: 0.08
Nodes (43): A11yNode, A11yRole, Button, ListItem, app(), app_states_are_spoken(), build_tree(), diff() (+35 more)

### Community 93 - "uia/mod.rs"
Cohesion: 0.09
Nodes (12): attach(), detach(), Handler, hwnd_of(), Item, on_message(), register_hotkey(), Root (+4 more)

### Community 94 - "HoverAction"
Cohesion: 0.13
Nodes (17): Hover, hover_back_on_the_icon_during_grace_keeps_it_open(), hover_dwells_then_opens_and_switches_instantly(), hover_grace_covers_the_trip_from_icon_to_popup(), hover_leaving_before_the_dwell_cancels(), HoverAction, Arm, Close (+9 more)

### Community 95 - "tile/mod.rs"
Cohesion: 0.14
Nodes (24): ACHROMATIC_SPREAD, badge_logo_takes_its_edge_color(), COHERENT, color_of(), contrast(), contrast_matches_wcag(), disc(), GREEN (+16 more)

### Community 96 - "MediaSnapshot"
Cohesion: 0.43
Nodes (4): debug_hides_text(), position_extrapolates_only_while_playing(), same_track_ignores_playback_state(), snap()

### Community 97 - "Root_Impl"
Cohesion: 0.11
Nodes (3): Item_Impl, Root_Impl, runtime_id()

### Community 98 - "on_tray_message"
Cohesion: 0.25
Nodes (9): delete_icon(), icon_data(), integration_tray_icon_add_restore_remove(), MenuEntry, on_tray_message(), remove_tray_icon_on_crash(), show_context_menu(), show_menu() (+1 more)

### Community 100 - "Ev"
Cohesion: 0.18
Nodes (12): Ev, Click, DwellElapsed, Enter, Leave, LeaveElapsed, Phase, Collapsed (+4 more)

### Community 101 - "PreviewHit"
Cohesion: 0.21
Nodes (11): hit_test(), is_media_source(), media_source_matches_aumid_or_exe_name(), MediaButton, Next, PlayPause, Previous, PreviewHit (+3 more)

### Community 102 - "Version"
Cohesion: 0.18
Nodes (6): numeric(), PreId, Alpha, Num, InvalidVersion, Version

### Community 103 - ".menu_picked"
Cohesion: 0.18
Nodes (10): App, app_file(), app_file_and_open_with_targets(), AppMenuFacts, is_exe(), is_path(), open_with_target(), window_label() (+2 more)

### Community 104 - "pages/animations/mod.rs"
Cohesion: 0.10
Nodes (18): ALL, Animations, LaunchStyle, Bounce, Pulse, Shake, ReduceMotion, FollowSystem (+10 more)

### Community 105 - ".autohide_update"
Cohesion: 0.19
Nodes (5): App, is_pointer(), hud_opacity(), hud_timing(), reduced_motion()

### Community 106 - "PrimaryBar"
Cohesion: 0.28
Nodes (4): create_window(), ExtraStrips, PrimaryBar, run()

### Community 107 - "shell/minimize/mod.rs"
Cohesion: 0.13
Nodes (16): Active, App, HANDOFF, Minimize, physical(), rect_of(), SECTION_INSET, union() (+8 more)

### Community 108 - "Row"
Cohesion: 0.33
Nodes (3): Ctx, fit_text(), TrayPanelPainter

### Community 109 - "Notice"
Cohesion: 0.38
Nodes (6): fresh(), fresh_is_the_newest_unseen_and_counts_the_rest(), Notice, notice(), notice_line(), toast_line()

### Community 110 - "paths/mod.rs"
Cohesion: 0.40
Nodes (10): APP_DIR, cache_dir(), cache_dir_follows_config_override(), config_dir(), env(), log_dir(), override_wins_and_empty_is_unset(), windows_log_dir() (+2 more)

### Community 112 - "core/mic/mod.rs"
Cohesion: 0.29
Nodes (8): app(), app_name(), dedupes_by_exe_case_insensitive_and_sorts(), keeps_different_exes_with_same_name(), mic_line(), mic_line_names_the_first_app_and_counts_the_rest(), MicApp, name_prefers_session_then_stem()

### Community 113 - "app_windows"
Cohesion: 0.16
Nodes (15): WindowId, window_icon_resource(), app_windows(), ComApartment, existing(), frame_bounds(), hwnd_of(), integration_own_window_lifecycle() (+7 more)

### Community 114 - "Item"
Cohesion: 0.17
Nodes (10): Item, About, CheckUpdates, Header, OpenSettings, Quit, ToggleDock, ToggleTheme (+2 more)

### Community 115 - ".on_callback"
Cohesion: 0.38
Nodes (4): AppBarNotice, FullScreen, Moved, None

### Community 117 - ".DragEnter"
Cohesion: 0.18
Nodes (3): DropTarget, DropTarget_Impl, Sink

### Community 118 - "ThumbOverlay"
Cohesion: 0.12
Nodes (6): register_class(), Thumb, Thumbnails, ThumbOverlay, unregister(), wndproc()

### Community 119 - "Settings"
Cohesion: 0.05
Nodes (23): Settings, anchor_top(), check(), peak_icon(), popup_sits_just_above_the_capsule_or_the_magnified_icon(), rect(), magnify_params(), motion_policy() (+15 more)

### Community 120 - "pages/appearance/mod.rs"
Cohesion: 0.16
Nodes (9): CornerRadiusMode, Capsule, Fixed, BACKGROUND_PRESETS, BRAND_BLUE, GRAPHITE, RADIUS_MODES, SILVER (+1 more)

### Community 121 - "LevelBars"
Cohesion: 0.25
Nodes (5): LevelBars, .ATTACK, .DECAY, .FREQ, .PHASE

### Community 122 - "OpenTarget"
Cohesion: 0.22
Nodes (7): App, OpenTarget, ConfigFolder, Issues, LogFolder, ReleasePage, Repository

### Community 123 - "TrayMenuState"
Cohesion: 0.22
Nodes (6): build_menu(), load_icon(), native_menu_has_layout_flags(), SHOWN, Tray, TrayMenuState

### Community 124 - "DockTokens"
Cohesion: 0.08
Nodes (31): a11y_tokens(), apply(), faint_accent_ring_uses_the_contrast_outline(), high_contrast_palette_is_system_colours_and_opaque(), ring_contrast(), Appearance, Preset, ClassicFrosted (+23 more)

### Community 126 - "PRD — WinMcDock"
Cohesion: 0.22
Nodes (9): Backlog priorizado para a primeira implementação desktop (Fase 1), Fluxos principais, Fora de escopo e backlog, Marco 0.1.0 (escopo definido pelo mantenedor no plano de execução da v0.1.0, 16/dez/2026), Personas, PRD — WinMcDock, Requisitos não funcionais, Roadmap (+1 more)

### Community 127 - "app_autostart/mod.rs"
Cohesion: 0.14
Nodes (12): command_exe(), is_enabled(), OWN_VALUE, reads_the_program_of_a_run_command(), real_enable_disable_roundtrip(), reg_err(), RUN_KEY, run_values() (+4 more)

### Community 128 - "Layout"
Cohesion: 0.33
Nodes (5): Layout, .BAR_PADDING, .BOTTOM_MARGIN, .ICON_SIZE, .ICON_SPACING

### Community 129 - "SystemSurface"
Cohesion: 0.22
Nodes (8): SystemSurface, Bluetooth, InputSwitcher, NetworkSettings, QuickSettings, SoundOutput, SoundSettings, VolumeMixer

### Community 130 - "10. Fluxos principais"
Cohesion: 0.33
Nodes (6): 10.1. Abertura de aplicativo, 10.2. Detecção de janelas, 10.3. Pipeline de ícones (ADR-015, Proposta), 10.4. Persistência de configurações, 10.5. Integração com o Windows, 10. Fluxos principais

### Community 131 - "AppId"
Cohesion: 0.13
Nodes (7): windows_changed(), AppId, RunningApp, String, WindowInfo, AppItem, group_running()

### Community 132 - "paint"
Cohesion: 0.24
Nodes (13): baseline(), CardRects, cross(), draw_icon(), ellipsize(), fill_rrect(), paint(), painter() (+5 more)

### Community 133 - "diff"
Cohesion: 0.53
Nodes (6): Change, Changed, Created, Destroyed, None, diff()

### Community 134 - "process_control/mod.rs"
Cohesion: 0.13
Nodes (7): force_quit(), guard_refuses_self_system_and_shell_hosts(), Handle, may_force_quit(), PROTECTED, real_terminate_child_and_refuse_self(), terminate()

### Community 135 - "logging/mod.rs"
Cohesion: 0.13
Nodes (7): init_logging(), KEEP_ROTATED, level_parsing(), LOG_FILE_NAME, MAX_BYTES, parse_level(), RotatingFile

### Community 138 - "animation/minimize/mod.rs"
Cohesion: 0.17
Nodes (16): Direction, IntoIcon, OutOfIcon, DURATION, FADE_FROM, fit_keeps_the_aspect_and_centres(), Flight, FlightFrame (+8 more)

### Community 139 - "instance/mod.rs"
Cohesion: 0.20
Nodes (6): acquire_single_instance(), InstanceGuard, integration_second_instance_signals_first(), second_acquire_is_refused_and_first_drop_frees_the_name(), signal_running_instance(), unique_name()

### Community 140 - "MicActivity"
Cohesion: 0.17
Nodes (13): MicActivity, DeviceEvents, MicWatch, Msg, Dirty, Stop, real_mic_self_capture_event(), run_watch() (+5 more)

### Community 141 - "TrayAction"
Cohesion: 0.33
Nodes (6): TrayAction, Command, ContextMenuPick, SetAutostart, ShowAbout, ToggleTheme

### Community 142 - "application/monitors/mod.rs"
Cohesion: 0.25
Nodes (14): covered_monitor(), full_screen_is_per_monitor_and_sticky(), full_screen_step(), mon(), only_a_window_covering_the_whole_monitor_is_full_screen(), perf_sample(), pick(), picks_choice_then_primary_then_first() (+6 more)

### Community 143 - "PremulImage"
Cohesion: 0.35
Nodes (7): axis_weights(), red_edge_has_no_dark_halo(), resize(), roundtrip_premul_is_stable(), solid_color_survives_all_scales(), to_premultiplied(), to_straight()

### Community 145 - "AnimationClock"
Cohesion: 0.23
Nodes (7): Animation, Continuous, Until, AnimationClock, continuous_until_cleared(), rest_means_no_frame_no_deadline(), timed_animation_ends_and_prunes()

### Community 146 - "DockState"
Cohesion: 0.11
Nodes (11): Published, AudioState, DockState, SystemControlKind, .ALL, Battery, Language, Microphone (+3 more)

### Community 147 - "PinnedApp"
Cohesion: 0.21
Nodes (14): aumid_is_kept_verbatim(), executable_ids_are_lowercased_and_trimmed(), launched_by(), PinnedApp, serde_roundtrip_is_identity(), window_debug_redacts_title(), add_pin(), move_pin() (+6 more)

### Community 148 - "state"
Cohesion: 0.44
Nodes (4): dock_is_foreground(), item(), none(), state()

### Community 150 - "PanelKey"
Cohesion: 0.29
Nodes (7): PanelKey, Activate, Down, Escape, Left, Right, Up

### Community 151 - "pathbuf"
Cohesion: 0.16
Nodes (6): to_image(), connect(), connect(), pin_target_text(), pin_target_text_per_kind(), Shared

### Community 160 - "node"
Cohesion: 0.33
Nodes (7): A11yAction, Focus, Hotkey, Invoke, node(), not_available(), send()

### Community 161 - "with_app"
Cohesion: 0.08
Nodes (14): explorer_restarted(), App, App, App, App, App, bgra_premul_to_rgba(), icon_px() (+6 more)

### Community 163 - "DropInput"
Cohesion: 0.18
Nodes (7): DropInput, Drop, Leave, Open, Over, Recycle, Registration

## Knowledge Gaps
- **283 isolated node(s):** `Left`, `Right`, `Home`, `End`, `Activate` (+278 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1155 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppId` connect `AppId` to `application/preview/mod.rs`, `render_test.rs`, `shell/mod.rs`, `windows/icons/mod.rs`, `DockState`, `PinnedApp`, `core/dock/mod.rs`, `pathbuf`, `window_manager/mod.rs`, `events/mod.rs`, `DropInput`, `store/mod.rs`, `presentation/control_center/mod.rs`, `dock_painter/mod.rs`, `Command`, `.kick`, `shell/icons/mod.rs`, `drop_target/mod.rs`, `preview_painter/mod.rs`, `catalog/mod.rs`, `view/mod.rs`, `taskbar_pins/mod.rs`, `Preview`, `MenuAction`, `shell/dock/mod.rs`, `shell/drag/mod.rs`, `DockItem`, `.menu_picked`, `App`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **What connects `Left`, `Right`, `Home` to the rest of the system?**
  _283 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `os_err` be split into smaller, more focused modules?**
  _Cohesion score 0.12477718360071301 - nodes in this community are weakly interconnected._
- **Why does `RgbaImage` connect `windows/icons/mod.rs` to `paint`, `application/preview/mod.rs`, `render_test.rs`, `tests.rs`, `windows/media/mod.rs`, `PremulImage`, `DockState`, `pathbuf`, `application/island/mod.rs`, `recycle_bin/mod.rs`, `island_painter/mod.rs`, `Island`, `presentation/control_center/mod.rs`, `normalize/mod.rs`, `dock_painter/mod.rs`, `BgraFrame`, `shell/icons/mod.rs`, `preview_painter/mod.rs`, `cache/mod.rs`, `view/mod.rs`, `solid`, `shell/dock/mod.rs`, `tile/mod.rs`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Should `launcher/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10158730158730159 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Settings` to `render_test.rs`, `shell/mod.rs`, `multi_dock/mod.rs`, `PinnedApp`, `pathbuf`, `application/island/mod.rs`, `with_app`, `super`, `store/mod.rs`, `Island`, `presentation/control_center/mod.rs`, `shell/system/mod.rs`, `general/mod.rs`, `view/mod.rs`, `pages/windows/mod.rs`, `shell/dock/mod.rs`, `pages/animations/mod.rs`, `.autohide_update`, `pages/appearance/mod.rs`, `DockTokens`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
- **Should `display/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09146341463414634 - nodes in this community are weakly interconnected._