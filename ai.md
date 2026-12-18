# Project Guide: Tahucchi Dashboard (Pure Rust)

Pure Rust (`eframe` / `egui`) native desktop control dashboard for **Tahucchi Bot**, built on a layered **MVU (Model–View–Update) + Repository Pattern** architecture and styled after Pebble's top header, animated sliding segmented pill navigation, sub-header status strip, tactile pill buttons, and 6 themes.

## Structure
- `src/main.rs` — thin `eframe::run_native` entrypoint (`1140×740`)
- `src/domain/` — `models.rs` pure domain data types (`ChatRow`, `UserProfile`, `McWorld`, `ModelUsage`, `DbSnapshot`, `LogLine`)
- `src/services/` — infrastructure & repositories:
  - `db_repository.rs` (`trait BotRepository`, `PostgresRepository`, `SqliteRepository`, `DbWorker` with cached channel-name enrichment)
  - `discord_api.rs` (`resolve_channel_name` over TLS `GET /api/v10/channels/{id}` using `DISCORD_TOKEN` to display real `#channel-name` / `DM: @user`)
  - `config_service.rs` (`AppConfig`, `EnvLine`, `.env` parser/writer with secret masking)
  - `process_service.rs` (`BotRunner` local `bot.py` runner & log ring buffer)
- `src/app/` — MVU core (`state.rs` with `Route::Settings`, `message.rs`, `update.rs`, `mod.rs`)
- `src/ui/` — Pebble UI layer (`fonts.rs` Monocraft loader with system CJK fallback `SystemCJK`, `theme.rs`, `components.rs` incl. vector `gear_icon_btn`, `format.rs`, `mod.rs` centered nav + `Wispbyte: Online`/`Local Mac` status, `views/{overview,customize,history,profiles,usage,settings}.rs`)
- `.github/pull_request_template.md` — mandatory PR summary (`what changes:`) and verification checkboxes (`tests:`)
- `.github/workflows/ci.yml` — runs `pr-template-check` on PRs and `cargo test --locked` on `ubuntu-latest`
- `.github/workflows/release.yml` — runs `cargo test --locked` + builds `macOS-arm64`, `Windows-x64`, and `Linux-x64` GitHub Releases on user-pushed `v*` tags or `workflow_dispatch`
- `docs/CONTRIBUTING.md` — branch naming prefixes (`feat/`, `fix/`, `docs/`, `refactor/`, `test/`, `chore/`, `hotfix/`), PR checklist, and local `/tmp` preview command

## Git & Release Workflow Rules
- **Branch first:** Always create a prefixed branch (`feat/...`, `fix/...`, `docs/...`, `refactor/...`, `test/...`, `chore/...`, `hotfix/...`) before making edits; never commit directly to `main`.
- **Push & tags:** Never run `git push` or create/push `v*` tags unless the user explicitly asks.
- **No persistent local `target/` builds:** Local `target/` builds are avoided to keep Mac disk usage light. For temporary offline checks, run `CARGO_TARGET_DIR="/tmp/tahucchi-dash-check" cargo test --offline` and delete `/tmp/tahucchi-dash-check` afterward.
