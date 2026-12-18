<p align="center">
  <img src="docs/assets/dashboard-preview.png" alt="Tahucchi Dashboard Preview" width="760">
</p>

# Tahucchi Dashboard

A clean desktop control panel built in pure Rust for managing and monitoring your bot across cloud and local sessions.

## Features

- **Overview:** Live activity feed, local runner console, active grudges, and recent worlds.
- **Customize:** Switch mood, AI models, and voice/bridge integrations cleanly from a sidebar.
- **Servers:** Browse Discord servers first, then inspect `#channel` chat history or user profiles with avatars and traits.
- **Usage:** Customizable time-period token graph (`24h`, `7d`, `14d`, `30d`, or custom days) and per-model breakdown.
- **Settings:** 12 color palettes (including Minecraft), GitHub release updater, built-in error reporting, and masked `.env` management.

<!-- Add feature screenshots under docs/assets/ when ready, e.g.: -->
<!-- ![Overview](docs/assets/overview.png) -->

## Build from Source

```bash
cargo build --release
```

Prebuilt binaries for macOS, Windows, and Linux are also available on the [**Releases**](https://github.com/TahuatauTempeh/tahucchi-dashboard/releases) page.

## Documentation

- [Architecture & Project Structure](docs/architecture.md)
- [Contributing & Branch Rules](docs/CONTRIBUTING.md)
- [AI Agent Guide](ai.md)
- [Security Policy](SECURITY.md)
- [License](LICENSE.md)
