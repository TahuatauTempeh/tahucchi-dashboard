# Contributing to Tahucchi Dashboard

## Branch Naming Convention
Always work on a descriptive feature or fix branch instead of committing directly to `main`:
- `feat/<short-name>` — new UI views, metrics, or integrations
- `fix/<short-name>` — bug fixes and layout/rendering repairs
- `docs/<short-name>` — documentation and workflow guides
- `refactor/<short-name>` — structural or MVU cleanups without behavior changes
- `test/<short-name>` — unit tests and CI checks
- `chore/<short-name>` — dependency or workflow maintenance
- `hotfix/<short-name>` — urgent production fixes

## Pull Request Checklist
Every pull request uses [`.github/pull_request_template.md`](../.github/pull_request_template.md) and is checked automatically by GitHub Actions:
1. Summarize your changes clearly under `what changes:`.
2. Verify and check all boxes (`- [x]`) under `tests:`.
3. Never commit secrets, `.env` files, personal local paths, or `target/` build directories.

## Local Preview Without Leaving `target/` Behind
```bash
CARGO_TARGET_DIR=/tmp/tdash cargo run --offline; rm -rf /tmp/tdash
```

## Releases
Maintainers cut releases manually by creating and pushing a `v*` tag (e.g. `v0.1.0`), which triggers [`.github/workflows/release.yml`](../.github/workflows/release.yml) to build portable binaries for macOS, Windows, and Linux.
