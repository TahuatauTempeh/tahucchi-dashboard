# Architecture & Project Structure

Tahucchi Dashboard follows a layered **MVU (Model–View–Update) + Repository Pattern** architecture in pure Rust (`eframe` / `egui`), keeping domain models, storage backends, process management, state transitions, and Pebble UI views cleanly separated.

---

## Layered Architecture

```mermaid
flowchart TD
    Main["main.rs (eframe Entry)"] --> AppMod["app/mod.rs (Poll -> View -> Update Loop)"]
    AppMod -->|"AppState"| Views["ui/ (Shell, Theme, Components, views/*)"]
    Views -->|"Vec<AppMessage>"| Update["app/update.rs (State Transitions)"]
    Update -->|"DbCommand"| Repo["services/db_repository.rs (BotRepository Trait + DbWorker)"]
    Update -->|"Start / Stop"| Proc["services/process_service.rs (BotRunner)"]
    Update -->|"Load / Save"| Cfg["services/config_service.rs (AppConfig & .env)"]

    Repo -->|"PostgresRepository"| Supa["Supabase PostgreSQL"]
    Repo -->|"SqliteRepository"| SQLite["Local SQLite"]
    Repo --> Models["domain/models.rs"]
    Views --> Models
```

---

## Directory Layout

- `src/domain/`
  - `models.rs` — Pure domain structs (`ChatRow`, `UserProfile`, `McWorld`, `ModelUsage`, `DbSnapshot`, `LogLevel`, `LogLine`) with zero UI/DB framework dependencies.
- `src/services/`
  - `db_repository.rs` — Defines `trait BotRepository` with `PostgresRepository` (`native-tls`) and `SqliteRepository` (`rusqlite`) implementations, executed on a dedicated background `DbWorker` thread.
  - `config_service.rs` — Persists `dashboard_config.json`, auto-detects `../Tahucchi`, and parses/writes `.env` cleanly with secret masking.
  - `process_service.rs` — Spawns and manages the local Python bot process unbuffered (`-u`), tagging streamed stdout/stderr logs cleanly (`Drop` stops child on exit).
- `src/app/` *(MVU Core)*
  - `state.rs` — `Route` enum & `AppState` (single source of truth Model).
  - `message.rs` — `AppMessage` enum representing all explicit UI/user intents.
  - `update.rs` — Pure/centralized state-transition handler (`handle_message`) dispatching side effects cleanly.
  - `mod.rs` — `TahucchiDashboardApp` (`eframe::App`), polling background events, invoking `ui::render`, and feeding emitted messages to `update::handle_message`.
- `src/ui/` *(Pure Pebble-Styled Views)*
  - `fonts.rs` — System Monocraft font loader (keeping `egui` defaults as CJK/emoji fallback).
  - `theme.rs` — 6 Pebble color palettes (`Midnight Dark`, `Disco Soft`, `Nordic Mist`, `Warm Paper`, `Forest Sage`, `Twilight Mocha`).
  - `components.rs` — Reusable Pebble widgets (`segmented_nav`, `primary_pill_btn`, `secondary_pill_btn`, `danger_pill_btn`, `badge_pill`, `draw_kpi_card`).
  - `format.rs` — Pure formatting helpers (`format_num`, `format_ts`, `format_channel`, `truncate_chars`).
  - `mod.rs` & `views/` — Top header, sub-header status strip, route switcher, and dedicated view modules (`overview.rs`, `customize.rs`, `history.rs`, `profiles.rs`, `usage.rs`).
