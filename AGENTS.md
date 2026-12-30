# AI Agent Instructions

Strict no backward compatibility or legacy code path no matter what.

## Project layout

- Backend: Rust (axum + sqlx/SQLite + aws-sdk-s3) at the repo root (`src/`), one binary `s3browser` with `server` and `index` subcommands. Every build, debug included, embeds the frontend (`build.rs` runs `bun run build` → `src/assets.rs`); there is no dev server.
- Frontend: Vite + React + TypeScript in `frontend/`. Package manager: `bun` (never npm).
- Container image: `packaging/Dockerfile` packages an already-built binary under `/opt/s3browser` (`versions/<version>`, `current`, `etc`, `var`); it compiles nothing.
- Search/indexing is documented in `docs/search.md`; preview hardening in `docs/preview-security.md`.

## Validation commands

Run these before reporting a task complete. All must exit clean.

### Backend (run from repo root)

```
cargo clippy --all-targets -- -D warnings
cargo test
```

Rust is kept as `cargo fmt` formats it under `rustfmt.toml`, and CI checks it. A `cargo fmt` reformat alone runs
neither of the above.

When a change touches the indexer, SQL, S3 access, or HTTP behaviour, also run
the end-to-end suite (real binary against a Silo S3 server, downloaded into
`tmp/tools` on first run):

```
./scripts/e2e.sh
```

On macOS, only when a change is specific to it: `./ci/unix/remote.sh -H macvm` copies this working tree to macvm and runs `ci/unix/ci.sh` there.

### Frontend (run from `frontend/`)

```
bun run lint --reporter=rdjson   # biome lint
bun run typecheck                # tsc
```

## Running locally

Don't run by default, but if you do need to run, use these commands from the repo root:

```
cargo run -- server --bind 127.0.0.1:8170   # whole app at http://127.0.0.1:8170
cargo run -- index --connection 1           # one-shot S3 → search index crawl
```

After a frontend change, rerun `cargo run` (or `cargo build`) before checking it in the browser: the bundle is compiled into the binary.

## Conventions

- The package version lives only in `Cargo.toml`; `frontend/package.json` has no version field. Bump it before a release, which refuses an existing tag.
- A release is made by the `Release (Manual)` workflow or, when GitHub Actions is down or has no runner, by `./scripts/publish-release.sh`, which builds the same assets and image on our own machines and publishes them (`--build-only` only builds). What each target builds is in `.github/workflows/build.yml` for the one and `ci/unix/release.sh` for the other: change the two together.
- Use the shared scripts of the sibling repo `../devtools` instead of writing one here, through thin wrappers that hold no logic (`ci/unix/remote.sh`, `scripts/publish-release.sh`), with this repo's values in `.devtools.conf`. Fix or extend a shared script there, not here: other repos use it too.
- Error handling: `anyhow` for application errors (main, indexer, S3 helpers), `thiserror` for the typed API error (`AppError` in `src/error.rs`), which always renders `{"error": "...", "code"?: "..."}`; internal/upstream errors return a generic message to clients and log the chain.
- The API contract (routes, JSON shapes, the `s3browser_auth_token` cookie) is what `frontend/src/services/api/` expects; change both sides together.
- On-disk state lives in `~/.s3browser`; in the container image, configuration and secrets are in `/opt/s3browser/etc` and databases in `/opt/s3browser/var` (`src/paths.rs`).
- Use the async Rust APIs by default.
- Use `tmp/` for temporary files (gitignored).
