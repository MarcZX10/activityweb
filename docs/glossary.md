# Glossary

Terms used across the code and these docs, with where each lives.

> Read this when: a word in code or docs is ambiguous (snapshot vs benchmark, coverage vs confidence, accent vs signal).

## Domain

| Term | Meaning | Where |
|---|---|---|
| **actiVIty** | The site's name. Always a capital VI. Rendered as live text in `LogoMark.svelte`. | [ops/brand-assets.md](ops/brand-assets.md) |
| **Old bench reports** (BuildWatch VI, formerly "actiVIty v1") | The data this site was seeded from. In UI text always "old bench reports" / "old score"; never the old site's name or repo. Older DB rows may still say "actiVIty v1" (rewritten for display by `oldReportsText`). | `research/buildwatch/` |
| **Build** | One community GTA VI PC port project. Row in `builds`; retired (not deleted) via `removed_at`. | [backend/database.md](backend/database.md) |
| **Snapshot** | A point-in-time record of a build's state (FPS reported, ratings, verified flag, ...). The newest snapshot is the current state. Append-only. | `snapshots` table, [tracking/history-and-events.md](tracking/history-and-events.md) |
| **Benchmark** | A measured run (avg FPS, frame-time log, GPU). The newest one feeds performance and pacing. | `benchmarks` table, [tracking/scoring.md](tracking/scoring.md) |
| **Score** | 0-100 weighted sum of five parts, computed per request by `score::compute`. Never stored. | `server/src/score.rs` |
| **Part** | One of performance (0.30), pacing (0.15), stability (0.25), graphics (0.20), story (0.10). | [tracking/scoring.md](tracking/scoring.md) |
| **Basis** | Provenance label on a part: measured from a log, rated by a tester, or reported. | `Part.basis` in `score.rs` |
| **Coverage** | Share of total weight that was actually measured. Below 0.5 there is no score. | `score.rs` |
| **Confidence** | high / medium / low, from verified flag, pacing log and coverage thresholds. | [tracking/scoring.md](tracking/scoring.md) |
| **Reference rig / reference GPU** | RTX 5060 Ti. FPS from other cards is flagged as not comparable. | `score.rs`, `api.rs` |
| **Pacing** | Share of frames under 50 ms in a frame-time log of at least 1,000 frames. | `score.rs` |
| **Repo / source** | A tracked code host location for a build (GitHub or Gitea/Forgejo). Untrackable sources (Discord, private) are labelled as such. | `repos` table, [tracking/tracker.md](tracking/tracker.md) |
| **Event** | Something that happened on a repo (commit, release, tag, fork) or to a build. Feeds `/activity`. | `events` table |
| **Baseline event** | `baseline=1`: tags already present on a repo's first sync. Stored but never shown. | [tracking/history-and-events.md](tracking/history-and-events.md) |
| **Tracker run** | One sync pass over all repos, logged in `tracker_runs`. | `tracker.rs` |
| **Estimator** | Browser-side formula estimating FPS for a user's GPU/CPU from `estimator-model.json`. | [tracking/estimator.md](tracking/estimator.md) |
| **Editor / editor token** | Person allowed to post snapshots via `POST /api/editor/...` with `Authorization: Bearer $EDITOR_TOKEN`. | [backend/api.md](backend/api.md) |
| **Overview** | `/api/overview`: the payload the root layout loads for every page. | [backend/api.md](backend/api.md) |
| **Preview build** | Static, hash-routed copy of the site with snapshot JSON (`PREVIEW=1`, `__PREVIEW__`). | [ops/preview-build.md](ops/preview-build.md) |
| **Pinned post** | An X post an editor pinned with `POST /api/editor/news`; stored in `news_pins` and shown as an X single-post embed when the X API is off. | [tracking/x-feed.md](tracking/x-feed.md) |
| **OG shell** | `index.html` served by `og::shell` with `<title>` and Open Graph / Twitter tags rewritten for the route, so link previews (Discord, X) show per-page cards. | `server/src/og.rs`, [ops/brand-assets.md](ops/brand-assets.md#open-graph-link-preview-images) |

## Design

| Term | Meaning | Where |
|---|---|---|
| **NCF / Mesh & Grain** | NativeCompute's design framework the site follows. Vendored read-only in `design/ncf-mesh/`. | [design/README.md](design/README.md) |
| **Mesh** | The only source of colour: gradient classes such as `.mesh-hero`, `.mesh-cover-N`, `.mesh-bar`. | `web/src/lib/ncf-mesh/mesh.css` |
| **Grain** | Noise overlay (`.grain`) on mesh surfaces. | `mesh.css` |
| **Signal** | The brand accent (ink): `--signal`, `bg-signal`, `bg-primary`. | [design/tokens-and-theming.md](design/tokens-and-theming.md) |
| **`--accent`** | In app code this is shadcn's hover fill, not the brand accent. | same |
| **R-xxx** | Rule ids in `design/ncf-mesh/RULES.md` (R-001 to R-086). | [design/ncf-mesh-reference.md](design/ncf-mesh-reference.md) |

## Related

- [README.md](README.md)
- [architecture.md](architecture.md)
- [known-issues.md](known-issues.md)
