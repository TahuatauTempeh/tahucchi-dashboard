# Security Policy

## Supported Versions

| Version | Target | Supported |
| ------- | ------ | --------- |
| `v0.1.x` | macOS arm64, Windows x64, Linux x64 | Yes (Current) |

---

## Reporting a Vulnerability

Please **do not** report security vulnerabilities (such as credential leaks, SQL handling flaws, or command execution issues) in public GitHub Issues or Pull Requests.

Instead, report them privately via GitHub's **Security** tab → **Advisories** → **Report a vulnerability** on this repository.

---

## Security Guidelines

- **Never commit secrets or local configs:** Keep `.env`, `dashboard_config.json`, database files, and personal machine paths out of Git.
- **Secret masking:** The `.env` editor masks `KEY`, `TOKEN`, `SECRET`, `PASSWORD`, and `DATABASE_URL` values by default in the UI.
- **Single bot instance:** Always stop your cloud host (e.g. Wispbyte) before starting the local bot process from the dashboard so two instances do not run on the same Discord token.
