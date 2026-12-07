# Local development

Toolchain, first run, the 5173 -> 8080 dev loop, and the checks to run before pushing.

> Read this when: you are setting up the repo for the first time, running the app to test a change, or something fails to start.

## Key files

| Path | What it does |
|---|---|
| `web/package.json` | Scripts: `dev` (`vite dev`), `build` (`vite build`), `preview` (`vite preview`), `check` (`svelte-kit sync && svelte-check`), `prepare` (`svelte-kit sync`). |
| `web/.npmrc` | `engine-strict=true` (but `package.json` declares no `engines`, so nothing is enforced). |
| `web/pnpm-lock.yaml` | pnpm lockfile v9 (pnpm 9 or newer). |
| `web/vite.config.ts` | Dev server proxy `server.proxy: { '/api': 'http://127.0.0.1:8080' }`; `__PREVIEW__` define; `#lib/page-options.js` alias for preview. |
| `server/Cargo.toml` | `edition = "2024"`; deps: axum 0.8, sqlx 0.9 (sqlite), tokio, reqwest (rustls), tower-http. |
| `server/src/main.rs` | Env vars, DB open + migrate + seed, background loops, router, bind. |
| `server/src/seed.rs` | `seed_if_empty`: imports `research/buildwatch/builds.json` on first start; `sync_if_changed`: applies a changed `builds.json` to an existing DB. |

## Prerequisites

| Tool | Requirement | Notes |
|---|---|---|
| Node | Not pinned (no `.nvmrc`, no `engines`). | Vite 8 / SvelteKit 3 need a current LTS; Node 22 is known to work in this environment. |
| pnpm | Not pinned (no `packageManager` field). | Lockfile v9, so pnpm 9+. pnpm 10.28 works. |
| Rust | Not pinned (no `rust-toolchain.toml`). | Edition 2024 needs Rust 1.85+. Rust 1.97 works. |
| clippy | Optional. | No clippy config in the repo; not part of the documented checks. |
| python3, curl | Only for `web/scripts/build-preview.sh`. | |
| sqlite3 CLI | Optional, for inspecting the DB and backups. | |

No system OpenSSL is needed: reqwest is built with `rustls`.

## First run

```sh
cd web
pnpm install
pnpm build                 # writes web/build (the server serves it)

cd ../server
cargo run --release        # listens on http://127.0.0.1:8080
```

On first start the server:

1. Creates `server/activity.db` (default `DATABASE_URL=sqlite://activity.db`, relative to the working directory) in WAL mode.
2. Runs `server/migrations/` (embedded).
3. Seeds from the BuildWatch data set if the DB is empty (log line: `seeded the database from the BuildWatch import`).
4. Starts the tracker (hourly without `GITHUB_TOKEN`, with a warning), the X news loop and the Discord loop. Set `TRACKER=off` to skip all three when you only need the seeded data.

Defaults assume you run the server from `server/`: `WEB_DIR` defaults to `../web/build`.

To start from a clean DB, stop the server and delete `server/activity.db`, `activity.db-wal`, `activity.db-shm`.

## Dev loop

Two terminals:

```sh
# terminal 1: API on 8080 (tracker off keeps logs quiet and avoids GitHub rate limits)
cd server && TRACKER=off cargo run

# terminal 2: front end with HMR on 5173
cd web && pnpm dev
```

- Open `http://localhost:5173`. Vite proxies only `/api/*` to `http://127.0.0.1:8080`; everything else comes from Vite.
- The server's own static serving (`web/build`) is irrelevant in this loop.
- If you changed `BIND` for the server, the proxy target in `web/vite.config.ts` is hard-coded and will not follow.
- Useful server commands: `cargo run --release -- sync` (one tracker run, then exit), `RUST_LOG=debug cargo run`.
- To exercise the editor API locally, start the server with `EDITOR_TOKEN=dev` and call `POST /api/editor/...` with `Authorization: Bearer dev` (example in the top-level `README.md`).

## Checks before pushing

| Check | Where | What it covers |
|---|---|---|
| `pnpm check` | `web/` | svelte-check + TypeScript. |
| `pnpm build` | `web/` | Production build compiles (adapter-static). |
| `cargo test` | `server/` | Scoring and import tests (in `server/src/*.rs`). |
| `cargo clippy` | `server/` | Optional; no lint config or CI enforces it. |
| `bash scripts/build-preview.sh` | `web/` | Only if you touched `api.ts`, routing, `nav.ts` or anything gated by `__PREVIEW__`. Needs `cargo build --release` first. |

The deploy workflow (`.github/workflows/deploy.yml`) runs `pnpm check`, `pnpm build` and `cargo test` on every push to `main` and only deploys if they pass, but run them locally first: a failing push is still on `main`. See [auto-deploy.md](auto-deploy.md).

## Common failures

| Symptom | Cause | Fix |
|---|---|---|
| Page shows an error about reaching the server, or `/api` returns 5xx in dev | Server not running on 8080, or Vite proxy target mismatch. | Start the server; keep `BIND=127.0.0.1:8080` in dev. |
| `http://127.0.0.1:8080/` returns 404 but `/api/health` returns `ok` | `web/build` missing, or `WEB_DIR` wrong for your working directory. | `pnpm build` in `web/`, or set `WEB_DIR` to an absolute path. |
| `Address already in use` on start | Another server (or the preview script's server on 8090) is running. | Stop it or set `BIND`. |
| `GITHUB_TOKEN is not set` warning | No token. | Harmless locally; or set a read-only token, or `TRACKER=off`. |
| Migration error after pulling | Local DB has state from an older/edited migration. | Delete the local `activity.db*` files and restart (it reseeds). |
| `svelte-check` complains about `$types` or missing generated files | `.svelte-kit/` not generated. | `pnpm check` runs `svelte-kit sync` first; or run `pnpm exec svelte-kit sync`. |
| `__PREVIEW__ is not defined` type errors | `src/app.d.ts` declares it; Vite defines it. | Run through Vite/svelte-check, not bare `tsc`. |
| `cargo` fails on edition 2024 | Rust older than 1.85. | `rustup update`. |

## How to change X

- **Change the dev proxy or port**: edit `server.proxy` in `web/vite.config.ts`; keep it in sync with the server's `BIND`.
- **Add a server env var**: read it with `var("NAME")` in `server/src/main.rs`, add it to `server/.env.example` and the table in the top-level `README.md`, and to [deploy.md](deploy.md) if production needs it.
- **Add a front-end script**: `web/package.json` `scripts`.

## Gotchas / known inconsistencies

- The binary does not read `.env`; export variables in your shell or use your process manager.
- `DATABASE_URL` and `WEB_DIR` defaults are relative to the working directory, so running the binary from elsewhere creates a new empty-then-seeded DB there and serves no front end.
- `engine-strict=true` in `web/.npmrc` has no effect without an `engines` field.

## Related

- [README.md](README.md)
- [preview-build.md](preview-build.md)
- [deploy.md](deploy.md)
- [../backend/config.md](../backend/config.md)
- [../backend/README.md](../backend/README.md)
- [../frontend/README.md](../frontend/README.md)
