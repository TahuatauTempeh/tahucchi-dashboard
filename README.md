# Tahucchi Dashboard

A pure **Rust** (`eframe` / `egui`) native desktop control dashboard for [**Tahucchi Bot**](https://github.com/TahuatauTempeh/tahucchi-bot), styled after **Pebble** with an animated sliding segmented nav, tactile pill buttons, and 6 selectable themes.

## Download Prebuilt Releases

1. Open the [**Releases**](https://github.com/TahuatauTempeh/tahucchi-dashboard/releases) page.
2. Download the archive for your OS (`Tahucchi-Dashboard-macOS-arm64.zip`, `Tahucchi-Dashboard-Windows-x64.zip`, or `Tahucchi-Dashboard-Linux-x64.tar.gz`).
3. Extract and launch **Tahucchi Dashboard**, then point **Customize → Tahucchi Folder** to your local `Tahucchi` bot folder (it auto-detects `../Tahucchi` automatically when placed side by side).

## Features

- **Overview & Live Runner:** Mood, Today's Tokens, Saved Messages, and Tracked Users KPI cards + `Start Bot` / `Stop Bot` local runner with color-coded live logs.
- **Customize & Masked `.env` Editor:** Override Tahucchi's live mood (`chill`, `sleepy`, `playful`, `annoyed`, `sad`, `warm`) across Supabase/SQLite and edit `.env` keys safely with secret masking.
- **History:** Browse & search saved Discord and Minecraft conversations per channel.
- **Profiles & Grudges:** Inspect/edit remembered user traits and clear silent-treatment grudges with 1 click.
- **Usage & Credits:** Track daily quota progress, total tokens, requests, and `429` rate-limit hits per AI model.

## Building from Source (Optional)

GitHub Actions builds releases automatically on `v*` tags via [`.github/workflows/release.yml`](.github/workflows/release.yml). To build locally instead:

```bash
cargo build --release
```

## Documentation

- [Architecture & Project Structure](docs/architecture.md) — Module layout, background DB worker, and UI design.
- [Contributing & Branch Rules](docs/CONTRIBUTING.md) — Branch naming conventions, PR checklist, and CI workflow.
- [AI Agent Guide](ai.md) — Codebase map and release workflow notes.
- [Security Policy](SECURITY.md) — Private vulnerability reporting and credential rules.
- [License](LICENSE.md) — MIT License.
