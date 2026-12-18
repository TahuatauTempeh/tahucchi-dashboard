# Project Guide: Tahucchi Dashboard (Pure Rust)

Pure Rust (`eframe` / `egui`) native desktop control dashboard (**Tahu**) for **Tahucchi Bot**, built on a layered **MVU (Model–View–Update) + Repository Pattern** architecture with `Tahu Cream` logo palette as default, tactile Pebble controls, 12 color themes (including `Minecraft`), GitHub release update checking, and direct GitHub bug reporting.

## Structure
- `src/main.rs` — thin `eframe::run_native` entrypoint (`Tahu`, `1140×740`) with `load_app_icon()` wiring the runtime window/dock icon from `assets/app_icon.png`
- `build.rs` — tracks `TAHU_RELEASE_VERSION` env changes and compiles `assets/app_icon.ico` into a Win32 resource via Windows SDK `rc.exe` when building on Windows targets (skipped gracefully if `rc.exe` is unavailable)
- `src/domain/` — `models.rs` pure domain data types (`ChatRow`, `UserProfile`, `DiscordUserMeta`, `DiscordGuild`, `McWorld`, `ModelUsage`, `UsagePoint`, `DbSnapshot`, `LogLine`)
- `src/services/` — infrastructure & repositories:
  - `db_repository.rs` (`trait BotRepository`, `PostgresRepository`, `SqliteRepository`, `DbWorker` with transparent one-shot auto-reconnect on idle pooler drops, cached Discord guilds, channels, user/avatar enrichment, and 90-day `usage_history`)
  - `discord_api.rs` (`fetch_bot_guilds`, `resolve_channel_info`, `resolve_user_profile` + PNG icon/avatar decoding via `image` over TLS using `DISCORD_TOKEN`)
  - `github_service.rs` (`APP_VERSION` preferring compile-time `TAHU_RELEASE_VERSION` with `Cargo.toml` fallback, `check_latest_release` against GitHub Releases API, `build_bug_report_url` for GitHub Issues, `open_in_browser`)
  - `music_service.rs` (`MusicPlayer` using persistent stdin/stdout `AVAudioPlayer` JXA on macOS / PowerShell `MediaPlayer` on Windows for live volume without restarting, pause/resume, seek slider + `m:ss` timestamps, and `pick_folder_dialog()`)
  - `mascot_service.rs` (`load_default_mascot_frames`, `load_mascot_frames`, pure-Rust GIF87a/89a LZW decoder, corner chroma-key background removal, `outline_only_rgba` with adjustable intensity, nearest-neighbor pixelation with configurable pixel grid, native file chooser)
  - `config_service.rs` (`AppConfig` stored in per-user app data when packaged with legacy exe-dir fallback, defaulting to `Tahu Cream`, incl. `refresh_interval_secs`, `default_tab`, `fetch_discord_meta`, mascot & music folder settings, `EnvLine`, `.env` parser/writer/upserter with secret masking)
  - `process_service.rs` (`BotRunner` local `bot.py` runner & log ring buffer)
- `src/app/` — MVU core (`state.rs` with 4 main tabs `Overview | Customize | Servers | Usage` + `Route::Settings`, `dialog_busy` guard, `CustomizeSection`, `ServerSubView`, `UsageRange`, `UpdateState`, Help/Music/Mascot state, logo/avatar/guild icon texture caches, `message.rs`, `update.rs`, `mod.rs` with background `DialogResult` polling for non-blocking native file/folder pickers)
- `src/ui/` — Pebble UI layer (`fonts.rs` Monocraft loader with system CJK fallback `SystemCJK`, `theme.rs` 12 palettes incl. default `Tahu Cream` & `Minecraft` + `selectable_labels = false`, `effects.rs` click sparks + custom pixel mouse cursor (`paint_pixel_cursor`) + drifting background shapes + route slide + refresh/settings pulse, `components.rs` tactile hover/press pills, 4-tab `segmented_nav`, `help_icon_btn`, `gear_icon_btn`, `format.rs`, `mod.rs` Tahu logo header + collapsible bottom music drawer with live volume & seek bar + per-page Help modal, `views/{overview,customize,servers,history,profiles,usage,settings}.rs` incl. Tahucchi folder `Browse...` picker, bottom-right default dancing character / 3D cube toggle, pixel-art mood cards, customizable Usage chart, swatch theme picker, About/Updates, and Bug Reporter)
- `assets/logo.png`, `assets/app_icon.png`, `assets/app_icon.ico`, `assets/mascot/default_dance.gif`, & `assets/music/` — embedded Tahu brand logo, 1024×1024 & multi-size `.ico` app icons (in default `Tahu Cream` palette), bundled transparent dancing character GIF, and music folder (plus custom user folder picker)
- `.github/pull_request_template.md` — mandatory PR summary (`what changes:`) and verification checkboxes (`tests:`)
- `.github/workflows/ci.yml` — runs `pr-template-check` on PRs and `cargo test --locked` on `ubuntu-latest`
- `.github/workflows/release.yml` — resolves the git tag version (`RELEASE_VERSION`), injects `TAHU_RELEASE_VERSION` into `cargo build --release --locked` and macOS `Info.plist`, runs `cargo test --locked`, generates `AppIcon.icns` into `Tahu.app` on macOS, and builds `macOS-arm64`, `Windows-x64`, and `Linux-x64` GitHub Releases on user-pushed `v*` tags or `workflow_dispatch`
- `docs/CONTRIBUTING.md` — branch naming prefixes (`feat/`, `fix/`, `docs/`, `refactor/`, `test/`, `chore/`, `hotfix/`), PR checklist, and local `/tmp` preview command

## Git & Release Workflow Rules
- **Branch first:** Always create a prefixed branch (`feat/...`, `fix/...`, `docs/...`, `refactor/...`, `test/...`, `chore/...`, `hotfix/...`) before making edits; never commit directly to `main`.
- **Push & tags:** Never run `git push` or create/push `v*` tags unless the user explicitly asks.
- **No persistent local `target/` builds:** Local `target/` builds are avoided to keep Mac disk usage light. For temporary offline checks, run `CARGO_TARGET_DIR="/tmp/tahucchi-dash-check" cargo test --offline` and delete `/tmp/tahucchi-dash-check` afterward.
