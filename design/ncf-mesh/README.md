# ncf-mesh design knowledge net

The design framework for **actiVIty**: every design rule, token and component spec from NativeCompute's NCF on the [`ncf-mesh`](https://github.com/NativeCompute/NCF/tree/ncf-mesh) branch ("Mesh & Grain"), packaged so a SvelteKit + Tailwind v4 + shadcn-svelte build can follow it without guessing.

Snapshot: `NativeCompute/NCF@262e7cc546a0d0aee1f6730bae763bbec56bff21` (2026-12-07, "Mesh phase 6", tag line `v0.5.1-mesh.1`). NCF was read only; nothing was written to it.

## Start here

1. **[`RULES.md`](RULES.md)**: the contract, as numbered rules (R-001…R-086). Read it before writing UI and again before handing work back.
2. **[`knowledge/`](knowledge)**: 18 notes, one topic each, with front matter (`id`, `tags`, `related`, `sources`).
3. **[`web/`](web)**: the drop-in kit for the site. `tailwind.css` is the one import.
4. **[`index/`](index)**: the searchable net built from all of the above plus the vendored upstream sources.

| Note | Covers |
|---|---|
| [01 principles](knowledge/01-principles.md) | The five rules, where the truth lives, web vs desktop on this branch |
| [02 colour](knowledge/02-colour.md) | Every colour role in light and dark, with use |
| [03 mesh and grain](knowledge/03-mesh-and-grain.md) | Hero, covers, mark, empty state, progress, marker, grain recipe |
| [04 typography](knowledge/04-typography.md) | Mona Sans cuts, the full type scale, case rules |
| [05 space, shape, depth](knowledge/05-space-shape-depth.md) | Spacing, radius scale, shadows, focus geometry |
| [06 motion](knowledge/06-motion.md) | Durations, easing, what moves, reduced motion, Svelte/Motion/GSAP use |
| [07 shell and layout](knowledge/07-shell-and-layout.md) | Title bar, sidebar, toolbar, inspector, status bar, home grid, responsive |
| [08 actions](knowledge/08-components-actions.md) | Buttons, segmented control, menus, tooltips, keycaps, spinner |
| [09 inputs](knowledge/09-components-inputs.md) | Fields, search, select, switch, slider |
| [10 display](knowledge/10-components-display.md) | Tiles, stats, rows, chips, tags, avatars, board, notes, empty state, icons |
| [11 overlays](knowledge/11-components-overlays.md) | Dialogs, confirmation, settings, command palette, toasts |
| [12 writing](knowledge/12-writing.md) | Voice, buttons, notices, errors, empty states, words we use |
| [13 brand](knowledge/13-brand.md) | Names, marks, maker line, font and code licences |
| [14 accessibility and QA](knowledge/14-accessibility-and-qa.md) | A11y rules and the "done" checklist |
| [15 web kit](knowledge/15-web-kit.md) | SvelteKit + Tailwind setup, utility vocabulary, forbidden utilities, what not to copy |
| [16 shadcn-svelte mapping](knowledge/16-shadcn-svelte-mapping.md) | Exact class overrides for Button, Tabs, Menus, Input, Switch, Badge, Card, Dialog, Tooltip, Sonner, Command, Sidebar, Table, Charts |
| [17 icons](knowledge/17-icons.md) | Icon style and every concept SVG path, with Lucide equivalents |
| [18 applying to actiVIty](knowledge/18-applying-to-activity.md) | Interpretation for a repo-stats site: screen map, honest stats, charts |

Notes 06 (library section), 09 (checkbox), 16 and 18 contain **interpretations** for the web stack; they are labelled. Everything else restates upstream values.

## The web kit

```css
/* src/app.css */
@import "tailwindcss";
@import "tw-animate-css";
@import "$lib/ncf-mesh/tailwind.css";
```

- `web/ncf-tokens.css`: NCF's generated Mesh tokens, unchanged except that `.light` / `.dark` (mode-watcher) also select a cast.
- `web/mesh.css`: Mona Sans, base layer, `.type-*` roles, and the only colour on the site: `.mesh-hero`, `.mesh-cover-N`, `.mesh-mark`, `.mesh-empty`, `.mesh-bar`, `.mesh-marker`, `.grain`.
- `web/tailwind.css`: shadcn-svelte variables pointed at NCF roles, NCF roles as utilities (`bg-panel`, `text-text-2`, `border-line`…), the NCF radius scale, stock shadows neutralised. Verified to compile with Tailwind 4.3.
- `web/mesh.ts`: `coverFor(id)` (same FNV-1a hash as NCF's desktop), `MOTION`, `reducedMotion()`.
- `web/fonts/`: Mona Sans variable woff2 + OFL licence.

## Searching the net

No API keys or model downloads: the vectors are TF-IDF (sublinear, L2-normalised), and search is hybrid BM25 + cosine with concept and tag boosts. Each chunk also carries its nearest neighbours, so the net can be walked.

```sh
node design/ncf-mesh/tools/search.mjs "primary button hover"
node design/ncf-mesh/tools/search.mjs "dialog footer" --kind knowledge --full
node design/ncf-mesh/tools/search.mjs --chunk "mesh#hero-mesh"
node design/ncf-mesh/tools/search.mjs --concept toast
node design/ncf-mesh/tools/search.mjs --rule R-070
node design/ncf-mesh/tools/search.mjs --token --signal-soft
python3 design/ncf-mesh/tools/build_index.py   # rebuild after editing any note
```

| File | Contents |
|---|---|
| `index/chunks.json` | Every chunk: `id` (`doc#heading`), `kind` (rule, knowledge, source, web), `path` + `anchor`, `text`, `tags`, `concepts`, `rules` cited, CSS `tokens` used, `related_docs`, `sources`, `similar` (top neighbours by vector). |
| `index/vectors.json` | `idf` table and a sparse unit vector per chunk. |
| `index/graph.json` | Nodes (concepts, docs, chunks, rules, tokens) and edges (`part_of`, `about`, `defines`, `cites`, `uses_token`, `similar`, `related`, `co_occurs`). |
| `index/concepts.json` | Each concept's keywords and the chunks about it. |

Dense embeddings can be added later by writing `index/embeddings.json` keyed by chunk id; the chunk ids are stable across rebuilds as long as headings don't change.

## Upstream sources (`source/`)

Verbatim copies, so the build never needs the NCF repo: `AGENTS.md`, `CHANGELOG.md`, `LICENSE` (MIT), `ncf.toml` (the token source of truth), `ncf-app-SKILL.md`, `docs/{design-language,components,motion,writing,brand,recipes,app-anatomy}.md`, `docs/reference/MESH-DESIGN-BRIEF.md`, `docs/reference/mesh-concept.html` (the interactive concept, open it in a browser), the reference screenshots `docs/reference/{home,cards,components}-{light,dark}.png`, `web/ncf-tokens.css`, and the `brand/` SVGs. Desktop-only docs (cloud, releasing) and Rust sources were read but not copied; their design values are already in the docs above.

## One thing to know

On the `ncf-mesh` branch NCF's own **web** stylesheet (`web/ncf.css`) still has the older v0.5.1 look, and NCF says not to mix the two. So the Mesh web look here is assembled from the Mesh tokens, the HTML concept and the desktop component specs, not from `ncf.css`. Don't import NCF's `ncf.css` or `ncf.js` into actiVIty.

NCF is © NativeCompute, MIT licensed (see `source/LICENSE`). Mona Sans is © The Mona Sans Project Authors, SIL OFL 1.1.
