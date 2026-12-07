# BuildWatch VI research (for actiVIty)

Read-only study of [Traizeryt/websiteport](https://github.com/Traizeryt/websiteport) at commit `ac74f71` (2026-12-07 19:09 UTC), the source of the live BuildWatch VI site (https://buildwatch-three.vercel.app/).

Files in this folder:

| File | What it holds |
|---|---|
| `builds.json` | Every tracked build with every field from `builds.js`, plus computed fields (`derived`), per-build score history rebuilt from 138 git commits, the low-end ranking, site constants, and 10 builds that were removed or renamed. |
| `estimator-model.json` | The "Performance Explorer" hardware estimator: 42 GPUs, 57 CPUs, measured FPS tables for 6 builds, per-build baselines and the full formula. |
| `README.md` | This file: TLDR, how the site works, data model, and what we should do better. |

## TLDR

BuildWatch VI is a fan-made leaderboard ("The Race") ranking community GTA VI PC port builds (console-to-PC translation forks such as VIctory, CNF, larpcity) by a single 0–100 "playable" score.

What it tracks, besides the front end:

1. **A hand-curated build list.** All data is a static JSON object in `builds.js`. Owners write a `.txt` per update and run `tools/update-builds.js`, which validates it, merges it by repo URL, re-sorts by score and cache-busts `index.html`. There is no database and no backend.
2. **Per build:** name, author, avatar, score (0–100), status (Playable / In-Game / Private / Boots / Menus / Not Booting), GPU vendor (nvidia, amd or both), OS (windows/linux), verified vs estimated, repo URL, optional releases URL and mirror URLs, last-updated time, a short description, long details, "what works" and "what's blocking" lists, four metrics (Avg FPS, Stability %, Graphics %, Story %) and a screenshot gallery.
3. **Benchmarks (13 of 21 builds):** test rig specs, FPS bars (average, median or 1% / 0.1% lows, min, max), frame-time stats (median, p90, p95, p99, frames over 50 ms and 100 ms, longest frame), VRAM growth over the session, and sometimes RAM/VRAM tables and memory notes. These are typed in by hand from logs (PresentMon, play.log, etc.).
4. **Readiness bars:** one per vendor, equal to the highest score of any verified build on that vendor (NVIDIA 93%, AMD 84% today). "We are X% away" = 100 minus the best verified score.
5. **Low-end ranking:** a separate hand-ordered list of 4 builds with their own low-end scores (tested on an RTX 5050, 8 GB VRAM, 16 GB RAM).
6. **Live GitHub activity:** a GitHub Actions workflow polls every GitHub repo in `builds.js` every ~5 minutes for forks, pushes, commits, releases and tags, and publishes an append-only `activity.json` to GitHub Pages. The site shows the 6 newest events. Activity never affects scores.
7. **Countdowns:** "Since EXE released" (from 2026-11-23 14:36 UTC) and "Playable build ETA" (to 2026-12-09), both hard-coded.
8. **Performance Explorer (`/estimate`):** compares two benchmarked builds side by side, and an "AI" estimator projects FPS, 1% lows, stability, bottleneck and stutter risk for a chosen GPU/CPU/RAM/OS/RT. It is a fixed client-side formula; the "AI analysis" loading steps are cosmetic.
9. **Announcements:** the newest post from `announcements.js` (posted with `tools/announce.js` by Traizeryt or tlafinas).
10. **Monetisation and analytics:** Google Tag Manager, Google AdSense and `@vercel/analytics`.

## How the site is built

- **Stack:** plain static HTML + one big `script.js` (1,440 lines) + a prebuilt Tailwind v4 `styles.css` (2,807 lines). Font: Plus Jakarta Sans. Dark theme (`#09090b`). PWA manifest. Hosted on **Vercel** (`vercel.json`: clean URLs, no trailing slash).
- **Pages:** `index.html` (hero + readiness bars + countdowns + The Race list + modals), `estimate.html` (Performance Explorer / Compare), `compare.html` (redirects to `/estimate?tab=compare`).
- **Modals:** How Prediction Works, How Scoring Works, What This Means, build Details/Benchmark, image gallery, submit-your-repo (links to Discord), GIMZZY download (Discord), CNF download (Fluxer).
- **Race tabs:** All, NVIDIA, AMD, Low-end, each with a count. Cards show rank, avatar, name, author, tags (Benchmarked, vendor, OS, Verified/Estimated, Low-end), score bar, description, the 4 metrics and buttons (Details/Benchmark, Images, Repo/Releases/Download, Mirror). Mirrors are globally switched off (`MIRRORS_ENABLED = false`).
- **Leftovers that do nothing:** `i18n.js` (10 languages, not loaded by any page), `estimator.js` (a copy of the estimator, also not loaded; the live copy is inline in `script.js`), Lovable/Vite/Vitest/shadcn configs with no `src/` folder, `script.js.tmp`.
- **History:** 255 commits since 2026-11-28, mostly "Add files via upload" through the GitHub web UI (Traizeryt 94, davpr 78, traizer2 70, Claude 8, rrxlb 3, Exiled 2). `updates/*.txt` holds 35 past update files.

## How GitHub tracking works (`tools/monitor-github.js` + `.github/workflows/buildwatch-monitor.yml`)

- Reads the repo list from `builds.js` (only `https://github.com/owner/repo` URLs; other hosts are skipped).
- For each repo, using the built-in `GITHUB_TOKEN` with 100-item pages, `Link` pagination and rate-limit/5xx retries (4 attempts, honours `retry-after` and `x-ratelimit-reset`):
  - `GET /repos/{r}/forks?sort=newest` → fork events
  - `GET /repos/{r}/events` → PushEvent (then `compare/{before}...{head}` to list every commit in the push) and tag CreateEvent
  - `GET /repos/{r}/commits` → commit events
  - `GET /repos/{r}/releases` → release events
  - `GET /repos/{r}/tags` → new tags (lightweight tags get a "first seen" time)
- Keeps a per-repo, per-endpoint cursor (`timestamp` + `idsAtTimestamp`) so only new items are emitted. The first run is a baseline and does not announce old activity.
- Downloads the previous `activity.json` from Pages, merges, de-duplicates by event id, sorts newest first, and only republishes when something changed. If the old feed can't be read, it refuses to publish rather than wipe history. 404/451 repos are kept with `unavailableStatus`.
- `REPOSITORY_RENAMES` rewrites history when a repo moves (e.g. `gamingwithhomie/larp` → `larpcity/larp`).
- The workflow runs on cron `2-59/5 * * * *`, and because GitHub often skips cron runs, each run sleeps 240 s and dispatches the next run itself.
- Feed schema (`schemaVersion: 1`): `{ initializedAt, updatedAt, repositories: { "owner/repo": { forks, events, commits, releases: {timestamp, idsAtTimestamp, initialized}, tags: ["name:sha"], initialized, unavailableStatus? } }, events: [{ id, type: fork|push|commit|release|tag, repo, actor, title, message?, createdAt, url, timestampKind? }] }`.
- 13 tests in `tests/monitor-github.test.js` (node:test).

Note: I could not download the live `activity.json` from this environment (network policy blocks `traizeryt.github.io`), so the feed's current contents are not in `builds.json`.

## Scoring: what the site says vs what the code does

- **Stated method:** every build tested on the same Xbox Series X profile, same prologue and open-world saves, shaders precompiled, DLSS where supported, frame generation off. Main rig RTX 5060 Ti 16 GB + Ryzen 5 7600X + 32 GB; low-end rig RTX 5050 8 GB + 16 GB.
- **In practice:** the score is a single number typed by hand. There is no formula linking it to FPS, stability, graphics or story. For example, VIvidia (69) has 80% stability and 85% graphics while Vesper (70) has 57% stability; Whiplash scores 55 with a private repo (`#`) and FPS 12.
- **Metric formats are inconsistent:** strings like `"85%"`, `"N/A"`, `"27.3"`. `builds.json` adds parsed numbers under `derived.metricsNumeric`.
- **Benchmark shapes differ by build:** most use `performance.bars`; Darner uses flat `avgFps/medianFps/...` plus a `memory` block; foxhound and VIctory-MA add `memoryTables`. Some benchmarks are "anchored to BuildWatch Lab telemetry" (tester counts), GIMZZY's is from 8 screenshots, and CNF's note says it "doesn't need to be benchmarked".
- **Scores churn and get reverted:** `scoreHistory` shows flips such as CNF 92→83→92→83→92 and VIctory Bogdy 60→90→60→90→60. The latest upload (`ac74f71`) put VIctory Bogdy back to 60 / estimated / FPS N/A, right after a commit that set it to 90 / verified / 25 FPS (`updates/2026-12-07-bogdy-90.txt`). It looks like a stale `builds.js` was re-uploaded.
- **Hard-coded hype:** "ITS ALMOST HERE.", a fixed Dec 9–10 prediction and countdown, and an estimator that pretends to run AI analysis.
- **Tracking gaps:** 7 of 21 builds are not on GitHub (Fluxer, Discord, oceanport.site, git.gtahub.st, git.leonida.now, private), so they get no activity tracking at all.

## Ideas for actiVIty (from the above)

- Store builds, benchmark runs, score changes and activity in a real database with history, instead of a hand-edited JS file, so every score change has a timestamp, author and reason.
- Derive the score from published, weighted sub-scores (performance, frame pacing, stability, graphics, completeness) and show the weights.
- One benchmark schema for every build, with the source of each number (our rig, developer-reported, community) and the raw log attached.
- Track non-GitHub hosts too (Gitea/Forgejo APIs for git.gtahub.st and git.leonida.now, and release pages), and show per-repo activity on each build page, not just 6 global events.
- Drop the countdown and "AI" theatre; show confidence and sample size instead.

## Every build at a glance

Score, status and metrics are exactly as in `builds.js`. Full text, benchmarks, images and history are in `builds.json`.

| # | Build | Author | Score | Status | Vendor | OS | Verified | FPS | Stability | Graphics | Story | Benchmark | Images | Host |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | larpcity | gamingwithhomie | 93 | Playable | nvidia | windows | yes | 28 | 85% | 90% | N/A | yes | 32 | github.com |
| 2 | CNF | CNF | 92 | Playable | nvidia | windows | yes | 19 | 90% | 92% | N/A | yes | 14 | fluxer.gg |
| 3 | OceanDrive | SpaYco | 91 | Playable | nvidia | windows | yes | 27.3 | 92% | 85% | N/A | yes | 16 | oceanport.site |
| 4 | GIMZZY (3.0 update) | GIMZZY | 90 | Playable | nvidia | windows | yes | 21 | 80% | 92% | N/A | yes | 26 | discord.gg |
| 5 | VIctory-xmem | lobomfz | 84 | Playable | amd | linux | yes | 22 | 87% | 85% | 20% | yes | 0 | github.com |
| 6 | Darner | tyr0nsur | 83 | Playable | nvidia | windows | yes | 17 | 80% | 85% | N/A | yes | 0 | git.gtahub.st |
| 7 | ReVIctory | ReTerryDavis | 82 | Playable | amd | windows | yes | 16 | 73% | 86% | 20% | yes | 60 | github.com |
| 8 | mandy | ProjectLeonida | 79 | Playable | nvidia | windows | yes | 15 | 69% | 83% | 20% | yes | 10 | git.leonida.now |
| 9 | foxhound | readmet3xt-lab | 77 | Playable | nvidia | windows | yes | 16 | 77% | 75% | 20% | yes | 3 | github.com |
| 10 | VIctory-MA | MahanYTT | 76 | Playable | nvidia | windows | yes | 15 | 80% | 82% | 20% | yes | 70 | github.com |
| 11 | Leila | tshadofr | 74 | Playable | nvidia | windows | yes | 14 | 68% | 75% | 20% | yes | 70 | github.com |
| 12 | JAXE | MrEikka | 72 | Playable | nvidia+amd | windows | yes | 13 | 60% | 80% | N/A | yes | 70 | git.gtahub.st |
| 13 | Vesper | monte-alt | 70 | Playable | amd | windows | yes | 11 | 57% | 90% | 20% | yes | 60 | github.com |
| 14 | VIvidia | RedLightDOWN | 69 | Playable | nvidia | windows | yes | 14 | 80% | 85% | 20% | no | 70 | github.com |
| 15 | victory-lowmem | lmaoroflexe | 68 | Playable | nvidia | windows | yes | 16 | 85% | 84% | 20% | no | 70 | github.com |
| 16 | Miranda | OBERON-gg | 65 | Playable | nvidia | windows | yes | 17 | 71% | 70% | 20% | no | 3 | github.com |
| 17 | Project Echidna | fauxn9 | 63 | Playable | nvidia | windows | yes | 15 | 70% | 72% | 20% | no | 70 | github.com |
| 18 | VIctory Bogdy | ByBogdy | 60 | In-Game | amd | windows | no (estimated) | N/A | 50% | 70% | 10% | no | 0 | github.com |
| 19 | hyphen | fxceless | 60 | Playable | nvidia | windows | yes | 19 | 80% | 63% | 5% | no | 60 | github.com |
| 20 | Whiplash | DexNom Team | 55 | In-Game | nvidia | windows | yes | 12 | 80% | 90% | 20% | no | 0 | none |
| 21 | VIctory-RTX3050-4gb | ImTaneax | 54 | Playable | nvidia | windows | yes | 5 | 80% | 70% | 20% | no | 70 | github.com |

Low-end ranking: 1. victory-lowmem (74), 2. Miranda (70), 3. Project Echidna (66), 4. VIctory-RTX3050-4gb (54).

Removed or renamed since launch: DexNom, KLBF Lab, Kelvaroq, VIctory-AMD, VIctory-NVIDIA, VIctory-Neymar, asda-nvidia (removed); GIMZZY → GIMZZY (3.0 update), gamingwithhomie / larp → larpcity (renamed). Their last records are under `removedBuilds` in `builds.json`.
