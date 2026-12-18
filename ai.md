# Project Guide: Tahucchi Dashboard (Pure Rust)

Pure Rust (`eframe` / `egui`) native desktop control dashboard for **Tahucchi Bot**, styled after Pebble's top header, sliding segmented pill navigation, sub-header status strip, tactile pill buttons, and multi-theme palettes.

## Structure
- `src/main.rs` — `eframe::run_native` window entry point (`1140×740`)
- `src/theme.rs` — 6 Pebble color palettes (`Midnight Dark`, `Disco Soft`, `Nordic Mist`, `Warm Paper`, `Forest Sage`, `Twilight Mocha`), sliding segmented nav, pill buttons, and badge chips
- `src/config.rs` — `AppConfig` persistence (`dashboard_config.json`) + `.env` parser/writer with secret masking
- `src/db.rs` — non-blocking background worker connecting to Supabase PostgreSQL (`postgres` + `native-tls`) or local SQLite (`rusqlite`) for `bot_state`, `chat_history`, `user_profiles`, `mc_worlds`, and `usage_logs`
- `src/runner.rs` — local `bot.py` process manager streaming color-coded stdout/stderr logs cleanly
- `src/app.rs` — 5 tabs (`Overview`, `Customize`, `History`, `Profiles`, `Usage`)
- `README.md`, `SECURITY.md`, `LICENSE.md`, `docs/architecture.md` — GitHub documentation
- `.github/workflows/release.yml` — multi-platform GitHub Actions build & Release workflow (`macOS-arm64`, `Windows-x64`, `Linux-x64`) triggered on `v*` tags or `workflow_dispatch`

## Release Builds (GitHub Actions)
Local `target/` builds are avoided to keep Mac disk usage light; push a tag (`v0.1.0`, `v0.1.1`, ...) or trigger `workflow_dispatch` to publish downloadable release archives on GitHub.
