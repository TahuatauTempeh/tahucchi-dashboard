# Architecture & Project Structure

Tahucchi Dashboard is a pure Rust desktop application (`eframe` / `egui`) designed around a non-blocking UI loop, background database worker, and child-process runner.

---

## Module Flow

```mermaid
flowchart TD
    UI["app.rs (Pebble Shell & 5 Tabs)"] --> Theme["theme.rs (6 Pebble Themes + Sliding Nav + Pill Buttons)"]
    UI --> Config["config.rs (dashboard_config.json + Masked .env Editor)"]
    UI -->|"mpsc DbCommand / DbEvent"| DB["db.rs (Background Worker)"]
    UI -->|"start / stop / logs"| Runner["runner.rs (bot.py Process & Log Streamer)"]

    DB -->|"TLS postgres crate"| Supa["Supabase PostgreSQL"]
    DB -->|"bundled rusqlite"| SQLite["Local SQLite (tahucchi_memory.db)"]
```

---

## Module Overview

- `src/main.rs` — Creates the `eframe` native desktop window (`1140×740`, min `880×560`).
- `src/theme.rs` — Pebble palettes (`Midnight Dark`, `Disco Soft`, `Nordic Mist`, `Warm Paper`, `Forest Sage`, `Twilight Mocha`), smooth sliding segmented pill bar, tactile pill buttons, badges, and cards.
- `src/config.rs` — Auto-detects the sibling `Tahucchi` folder, saves `dashboard_config.json`, and parses/writes `.env` cleanly with secret masking.
- `src/db.rs` — Dedicated background thread reading/writing `bot_state`, `chat_history`, `user_profiles`, `mc_worlds`, and `usage_logs` across Supabase PostgreSQL (`native-tls`) or SQLite without ever stalling the UI thread.
- `src/runner.rs` — Spawns the local Python bot unbuffered (`-u`), tags stdout/stderr lines (`Info`, `Voice`, `Mc`, `Error`), and stops the child cleanly on exit (`Drop`).
- `src/app.rs` — Renders the top header, sub-header status strip, and 5 tabs (`Overview`, `Customize`, `History`, `Profiles`, `Usage`).
