# Preview build

A fully static, self-contained copy of the site (hash routing + JSON snapshot of the API) that can be hosted anywhere without the Rust server.

> Read this when: you need a shareable static preview, you change code gated by `__PREVIEW__`, or you need fresh screenshots.

## Key files

| Path | What it does |
|---|---|
| `web/scripts/build-preview.sh` | Builds with `PREVIEW=1`, patches `index.html`, starts a throwaway server, snapshots the API to JSON, bundles build icons. Output: `web/build-preview/`. |
| `web/vite.config.ts` | `preview = process.env.PREVIEW === '1'` switches adapter output, `appDir`, router type, the page-options alias and `__PREVIEW__`. |
| `web/src/lib/page-options.ts` | Normal build: `export const ssr = false; export const prerender = false;` |
| `web/src/lib/page-options.preview.ts` | Preview build: `export {};` (SvelteKit refuses page options with the hash router). Swapped in via the `#lib/page-options.js` alias. |
| `web/src/routes/+layout.ts` | `export * from '#lib/page-options.js';` (the alias target). |
| `web/src/lib/api.ts` | `api()`, `previewFile()`, `previewActivity()`: in preview, reads `./data/*.json` instead of `/api/*`. |
| `web/src/lib/nav.ts` | `navigate()`: sets `location.hash` in preview instead of `goto`. |
| `web/src/routes/+layout.svelte` | `previewLinks` capture-phase click handler rewrites `/path` links to `#/path` in preview. |
| `web/src/lib/components/app/AppShell.svelte` | Shows "Preview with a data snapshot. Live tracking runs on the server." when `__PREVIEW__`. |
| `web/src/app.d.ts` | Declares `const __PREVIEW__: boolean`. |

## How it differs from the normal build

| | Normal (`pnpm build`) | Preview (`PREVIEW=1`) |
|---|---|---|
| Output dir | `web/build/` | `web/build-preview/` |
| Adapter | adapter-static, `fallback: 'index.html'` | adapter-static, no fallback, single `index.html` |
| Router | `pathname` | `hash` (`#/builds/x`) |
| App dir | `_app` | `app` (the preview host reserves names starting with `_`) |
| Page options | `ssr = false`, `prerender = false` | none (`page-options.preview.ts`) |
| Data | Live `/api/*` from the Rust server | Static `./data/*.json` captured at build time |
| Activity paging/filters | Server side | Client side over `data/activity.json` (`previewActivity`, max 200 events) |
| Build icons | Remote avatar URLs | Downloaded to `icons/` and rewritten to `./icons/<id>.<ext>` where possible |
| Server needed | Yes | No; any static host, any sub-path (`paths.relative: true` + the `sed` patches) |
| Live tracking, X news, Discord counts, editor API | Yes | No. Snapshot taken with `TRACKER=off`, so `news.json` and `discord.json` hold the empty initial state (no posts, null member counts). |

Snapshot files written to `web/build-preview/data/`: `overview.json`, `builds-all.json` (`/api/builds?removed=true`), `activity.json` (`/api/activity?limit=200`), `method.json`, `estimator.json`, `news.json`, `discord.json`, and `builds/<id>.json` for every build including removed ones.

`previewFile()` maps API paths to these files: `/builds?removed...` -> `builds-all.json`, `/builds/<id>` -> `builds/<id>.json`, anything else `/<name>` -> `<name>.json`. Note there is no plain `builds.json`: a call to `/builds` without `removed` would 404 in preview.

## How to produce it

Prerequisites: `pnpm install` done in `web/`, `python3`, `curl`, and a release server binary.

```sh
cd server && cargo build --release        # the script does NOT build it
cd ../web && bash scripts/build-preview.sh
# -> "Bundled N/M build icons" and "Preview written to web/build-preview"
```

What the script does, in order:

1. `PREVIEW=1 npx vite build` (uses `npx`, not `pnpm`).
2. `sed` on `build-preview/index.html`: makes `/app/` and `/favicon.svg` links relative (not the `/og/og-home.jpg` link-preview URLs from `app.html`, which stay root-relative; harmless since the preview is not crawled, and `og.rs` does not run there); changes the title to `actiVIty preview` and inserts a `<meta name="claude:search" ...>` description.
3. Starts `../server/target/release/activity-server` with a temp DB (`mktemp -d`), `TRACKER=off`, `BIND=127.0.0.1:8090`, `WEB_DIR=build`; waits for `/api/health`.
4. Fetches each endpoint into `build-preview/data/`.
5. Python step: downloads each build's `avatarUrl` (or `https://avatars.githubusercontent.com/<owner>?s=96` for GitHub repos) into `build-preview/icons/` and rewrites `avatarUrl` in every JSON file.
6. Kills the server on exit (`trap`).

Because the DB is fresh and the tracker is off, the snapshot reflects the **seed data only** (BuildWatch import), not your local DB or production.

## How to host it

- Upload the whole `web/build-preview/` folder to any static host. Entry point: `index.html`. All asset paths are relative, so a sub-path works.
- The `claude:search` meta tag and the "no leading underscore" rule suggest it is published as a Claude Artifact (multi-file). Any static host (S3, Pages, nginx `root`) also works; if the host ignores `_` folders this build is already safe.
- `web/build-preview/` is gitignored; do not commit it.

## Screenshots workflow

There is no screenshot script in the repo. Existing screenshots are in the project share (not in git):

- `/mnt/project-files/activity/screenshots/overview-dark.png`, `build-detail-light.png`: 2880x2000 PNG, i.e. a 1440x1000 viewport at device scale factor 2.
- `/mnt/project-files/brand/og/og-*.png`: 1200x630 Open Graph images, one per page (see [brand-assets.md](brand-assets.md)).

Recommended way to regenerate them (manual):

1. Serve either the live app (`cargo run --release` with `web/build`) or the preview (`python3 -m http.server -d web/build-preview 8000`).
2. Use a headless browser (e.g. Playwright) with viewport 1440x1000, `deviceScaleFactor: 2`, and `colorScheme: 'dark'` or `'light'` (the app uses `mode-watcher` with `defaultMode="system"`, so the emulated colour scheme picks the theme).
3. Wait for the 600 ms page-load reveal to finish (or emulate `prefers-reduced-motion: reduce`) before capturing.
4. Preview URLs use the hash: `http://localhost:8000/#/builds/<id>`.
5. Save as `<page>-<theme>.png` and copy into the share (agents treat the share as read only; ask the user to place files there).

## How to change X

- **New API endpoint used by the front end**: add a `get <path> <file>` line in `build-preview.sh` and, if the path does not map 1:1, a case in `previewFile()` in `web/src/lib/api.ts`. Otherwise the preview breaks on that page.
- **New query-param behaviour on an endpoint**: the preview ignores query strings except for `/activity` (handled in `previewActivity`) and `/builds?removed`. Add client-side handling if needed.
- **New page option** (e.g. `export const trailingSlash`): add it to `page-options.ts` only; keep `page-options.preview.ts` empty.
- **New in-app navigation**: use `<a href="/...">` (rewritten by `previewLinks`) or `navigate()` from `web/src/lib/nav.ts`; do not call `goto` directly.
- Check: `bash scripts/build-preview.sh`, then open `web/build-preview/index.html` through a static server and click through every route.

## Gotchas / known inconsistencies

- The script runs whatever binary is at `server/target/release/activity-server`; if it is stale, the snapshot reflects old API shapes.
- `WEB_DIR=build` makes the throwaway server point at `web/build` (unused, harmless).
- Port 8090 must be free; the health wait loop gives up silently after about 10 s and later `curl -f` calls then fail the script.
- Build screenshots and other images inside build detail JSON are not bundled, only icons; they still load from their original hosts.
- `python3 -c "... open('$out/builds-all.json') ..."` is an inline interpolation; paths with quotes would break it (not an issue with the fixed paths used).

## Related

- [README.md](README.md)
- [local-dev.md](local-dev.md)
- [brand-assets.md](brand-assets.md)
- [../frontend/routes.md](../frontend/routes.md)
- [../frontend/data-and-state.md](../frontend/data-and-state.md)
- [../backend/api.md](../backend/api.md)
