# Project Guide: Tahucchi Dashboard (Pure Rust)

Pure Rust (`eframe` / `egui`) native desktop control dashboard for **Tahucchi Bot**, built on a layered **MVU (Model–View–Update) + Repository Pattern** architecture and styled after Pebble's top header, animated sliding segmented pill navigation, sub-header status strip, tactile pill buttons, and 6 themes.

## Structure
- `src/main.rs` — thin `eframe::run_native` entrypoint (`1140×740`)
- `src/domain/` — `models.rs` pure domain data types (`ChatRow`, `UserProfile`, `McWorld`, `ModelUsage`, `DbSnapshot`, `LogLine`)
- `src/services/` — infrastructure & repositories:
  - `db_repository.rs` (`trait BotRepository`, `PostgresRepository`, `SqliteRepository`, `DbWorker`)
  - `config_service.rs` (`AppConfig`, `EnvLine`, `.env` parser/writer with secret masking)
  - `process_service.rs` (`BotRunner` local `bot.py` runner & log ring buffer)
- `src/app/` — MVU core (`state.rs`, `message.rs`, `update.rs`, `mod.rs`)
- `src/ui/` — Pebble UI layer (`fonts.rs` Monocraft loader with CJK/emoji fallback, `theme.rs`, `components.rs`, `format.rs`, `mod.rs` centered nav + `Wispbyte: Online`/`Local Mac` status, `views/{overview,customize,history,profiles,usage}.rs`)
- `.github/workflows/release.yml` — runs `cargo test --locked` + builds `macOS-arm64`, `Windows-x64`, and `Linux-x64` GitHub Releases on user-pushed `v*` tags or `workflow_dispatch`

## Release Builds (GitHub Actions)
Local `target/` builds are avoided to keep Mac disk usage light; the user decides when to create/push `v*` tags (never auto-tag). For temporary offline checks, use `CARGO_TARGET_DIR="/tmp/tahucchi-dash-check" cargo test --offline` and delete `/tmp/tahucchi-dash-check` afterward.
