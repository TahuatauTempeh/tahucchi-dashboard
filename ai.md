# Project Guide: Tahucchi Dashboard (Pure Rust)

Pure Rust (`eframe` / `egui`) native desktop control dashboard (**Tahu**) for **Tahucchi Bot**, built on a modular **MVU (Model–View–Update) + Repository Pattern** architecture with `Tahu Cream` logo palette as default, tactile Pebble controls, 12 color themes (including `Minecraft`), GitHub release update checking, and direct GitHub bug reporting.

## Coding Style & Paradigm
- **Paradigm:** Modular Rust (MVU + Repository Pattern), grouped into small focused files by responsibility.
- **Naming:** `camelCase` functions/methods, lowercase `snake_case` variables/parameters/constants (no `UPPER_SNAKE_CASE`), `PascalCase` types, lowercase `snake_case` file and folder names.
- **Comments:** Plain casual lowercase comments above lines and logical steps, `// fn sig` + `// └── ...` header blocks above functions, and simple section labels without dashes or banners.
- **Lint note:** `src/main.rs` and `build.rs` use `#![allow(non_snake_case, non_upper_case_globals)]` so `camelCase` functions and lowercase `snake_case` constants compile with 0 warnings.

## Structure
- `src/main.rs` — thin `eframe::run_native` entrypoint (`Tahu`, `1140×740`) wiring `app_icon::loadAppIcon()`
- `src/app_icon.rs` — decodes `assets/app_icon.png` into a 256×256 RGBA window/dock icon
- `build.rs` — tracks `TAHU_RELEASE_VERSION` env changes and embeds `assets/app_icon.ico` into Windows builds via `rc.exe`
- `src/domain/` — pure domain models split by concern:
  - `mod.rs`, `chat_models.rs`, `user_models.rs`, `usage_models.rs`, `system_models.rs`
- `src/services/` — infrastructure & repositories split into focused folders:
  - `audio/` (`mod.rs`, `audio_files.rs`, `music_player.rs`, `voice_and_sfx.rs`) — persistent stdin/stdout `AVAudioPlayer` JXA (macOS, with automatic `AVAudioFile` → temp `.caf` fallback so short OGG Opus clips always play) / PowerShell `MediaPlayer` (Windows) background music player with live volume/seek, `shuffle` (`pickNextIndex` avoiding immediate repeats, persisted via `AppConfig::music_shuffle`), clean display titles (`formatTrackDisplayName`), independent `DialogueVoicePlayer`, looping `LoadingAudioPlayer` (`loading_music_scale = 0.78`, smooth fade-out), persistent low-latency macOS OGG Opus SFX daemon (`playSfxBytes`), and native folder pickers
  - `chat/` (`mod.rs`, `chat_types.rs`, `prompt_builder.rs`, `chat_client.rs`) — direct Groq/OpenRouter (`cloud`) or Ollama (`local`) client mirroring `bot.py`'s kuudere/deadpan persona prompt
  - `config/` (`mod.rs`, `app_config.rs`, `env_file.rs`) — `AppConfig` persistence (exact `config.json` serde field names preserved), volume scaling (`effectiveMusicVolume`, `effectiveVoiceVolume`, `effectiveSoundVolume`), and `.env` parser/writer/upserter with secret masking
  - `database/` (`mod.rs`, `repository_trait.rs`, `postgres_repository.rs`, `sqlite_repository.rs`, `database_worker.rs`) — `BotRepository` trait, Postgres/SQLite backends, transparent reconnect-and-retry on idle pooler drops, atomic `SaveChatTurn` transaction, Discord metadata caching, and 90-day `usage_history`
  - `discord/` (`mod.rs`, `http_client.rs`, `discord_client.rs`) — raw TLS HTTP client + `decodeChunked` and Discord API lookups (`fetchBotGuilds`, `resolveBotProfile`, `resolveChannelInfo`, `resolveUserProfile`)
  - `github/` (`mod.rs`, `release_checker.rs`, `bug_reporter.rs`) — `app_version` (`TAHU_RELEASE_VERSION` with `Cargo.toml` fallback), `checkLatestRelease`, `buildBugReportUrl`, `openInBrowser`
  - `mascot/` (`mod.rs`, `gif_decoder.rs`, `image_effects.rs`) — pure-Rust GIF87a/89a LZW decoder, corner chroma-key background removal, `outlineOnlyRgba`, nearest-neighbor `pixelateRgba`, and native file chooser
  - `process/` (`mod.rs`, `bot_runner.rs`) — local `bot.py` runner and stdout/stderr ring buffer
- `src/app/` — MVU core:
  - `mod.rs` — `TahucchiDashboardApp`, `DialogResult`, startup wiring, `pollBackground`, and `eframe::App::update`
  - `message.rs` — `AppMessage` enum for every UI-emitted event
  - `state/` (`mod.rs`, `navigation_types.rs`, `chat_state.rs`, `notification_state.rs`, `app_state.rs`) — `Route` (`all_routes`, `route_labels`), `CustomizeSection`, `ServerSubView`, `UsageRange`, `UpdateState`, `OverviewPopup`, `pruneSyncedChatEntries`, notification center state, and `AppState`
  - `update/` (`mod.rs`, `navigation_handlers.rs`, `audio_and_mascot_handlers.rs`, `chat_handlers.rs`, `settings_and_data_handlers.rs`) — `handleMessage` dispatcher and focused domain handlers
- `src/ui/` — Pebble UI layer:
  - `mod.rs` — root `render` orchestrator
  - `header_panel.rs` — top Tahu header (`renderTopHeader`) and collapsible bottom music drawer (`renderMusicBar`)
  - `help_modal.rs` — contextual per-page help modal (`renderPageHelpModal`)
  - `fonts.rs` — Monocraft font loader with system CJK fallback (`SystemCJK`)
  - `format.rs` — `formatNumber`, `formatChannel`, `formatChannelNamed`, `formatTimestamp`, `truncateCharacters`
  - `theme/` (`mod.rs`, `palette.rs`, `presets.rs`) — `ThemePalette` (`applyVisuals`, `cardFrame`, `subtleFrame`) and 12 `theme_presets` including default `Tahu Cream` & `Minecraft`
  - `effects/` (`mod.rs`, `decorative_shapes.rs`, `pixel_cursor.rs`, `ui_effects.rs`) — click sparks, drifting shapes, 2.0s refresh shimmer, 5.0s staged startup reveal (32 bubbles & double pop rings), and custom pixel mouse cursor
  - `components/` (`mod.rs`, `pill_buttons.rs`, `header_icons.rs`, `radial_navigation.rs`, `notifications.rs`, `loading_screen.rs`) — tactile pills, KPI cards, `gearIconBtn`/`helpIconBtn`/`bellIconBtn`/`refreshPillBtn`, left-edge semi-circle `renderRadialNav`, notification popup + swipeable top toasts, and startup Wispbyte sync loading screen
  - `views/` — six modular page folders:
    - `overview/` (`mod.rs`, `live2d_assets.rs`, `live2d_hero.rs`, `mascot_widget.rs`, `overview_popups.rs`) — animated 100×50 Live2D Tahucchi hero with poke SFX/annoyed overlays/Japanese voices, KPI strip, dancing mascot or rotating 3D cube, and bottom pop-up docks
    - `chats/` (`mod.rs`, `bot_avatar.rs`, `details_popup.rs`, `message_list.rs`) — full-width social-style `#chats` view with pixelated 24×24 Discord bot avatar, left/right bubbles, pixelated 12×9 cloud sync icon, centered Details popup, and composer with Up/Down history
    - `customize/` (`mod.rs`, `mood_picker.rs`, `model_and_integrations.rs`) — sidebar switching between pixelated Live Mood cards, AI & Models presets, and Voice & Minecraft toggles
    - `servers/` (`mod.rs`, `server_cards.rs`, `channel_history.rs`, `user_profiles.rs`) — server card picker drilling down into searchable channel History and User Profiles with Discord avatars and collapsible traits dropdown
    - `usage/` (`mod.rs`, `usage_buckets.rs`, `usage_chart.rs`) — daily quota progress bar, `24h`/`7d`/`14d`/`30d`/Custom range chart with 429 markers, and per-model breakdown table
    - `settings/` (`mod.rs`, `appearance_and_audio.rs`, `mascot_and_chat_settings.rs`, `bot_and_env_settings.rs`, `updates_and_bugs.rs`) — collapsible accordion sections for Appearance/Themes, Chats & AI Backend, live Audio mixer, Mascot widget, Sync & Startup, Bot Folder & Quota, Secrets/\.env editor, About & Updates, and GitHub Bug Reporter
- `assets/logo.png`, `assets/app_icon.png`, `assets/app_icon.ico`, `assets/tahucchi_live2d.gif`, `assets/mascot/default_dance.gif`, `assets/sfx/*.ogg`, `assets/voices/line_{0..11}.ogg`, & `assets/music/*.ogg` — embedded icons, animations, all-OGG Opus bundled audio: SFX (`poke`, `annoyed`, `ui_click`, `transition_reveal`, `loading_loop` leveled for 0 clips), 12 cleaned Japanese kuudere Qwen3-TTS voice clips (no leading reference bleed, fixed `line_6` EOS hallucination, trimmed trailing breaths, `highpass=f=85` + `loudnorm`, `36 kbps` Opus), dancing GIF, and 10 varied bundled piano OGG Opus tracks with clean filenames and `-3.5 dB` / `-2.5 dB` soft-limited headroom (0 decoded clips)
- `.github/pull_request_template.md`, `.github/workflows/{ci,release}.yml`, & `docs/CONTRIBUTING.md` — PR checklist, CI tests, cross-platform release workflow, and branching rules

## Git & Release Workflow Rules
- **Branch first:** Always create a prefixed branch (`feat/...`, `fix/...`, `docs/...`, `refactor/...`, `test/...`, `chore/...`, `hotfix/...`) before making edits; never commit directly to `main`.
- **Push & tags:** Never run `git push` or create/push `v*` tags unless the user explicitly asks.
- **No persistent local `target/` builds:** Local `target/` builds are avoided to keep Mac disk usage light. For temporary offline checks, run `CARGO_TARGET_DIR="/tmp/tahucchi-dash-check" cargo test --offline` and delete `/tmp/tahucchi-dash-check` afterward.
