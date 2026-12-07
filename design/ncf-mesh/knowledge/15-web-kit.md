---
id: web-kit
title: Applying ncf-mesh in SvelteKit + Tailwind v4
tags: [web, sveltekit, tailwind, css, setup, dark-mode, mode-watcher, fonts, implementation]
related: [shadcn, colour, mesh, typography, motion, activity]
sources: [web/ncf-tokens.css, web/mesh.css, web/tailwind.css, web/mesh.ts, source/docs/reference/mesh-concept.html]
---

# Applying ncf-mesh in SvelteKit + Tailwind v4

## The files

| File | What it is |
|---|---|
| `web/ncf-tokens.css` | NCF's generated Mesh tokens (verbatim from upstream, plus `.light`/`.dark` class selectors). Every colour, radius, shadow, duration, type row and layout size as a CSS variable. Default cast is dark; `prefers-color-scheme: light` switches when no class/attribute is set; `[data-theme]` or `.light`/`.dark` force a cast. |
| `web/mesh.css` | Mona Sans `@font-face`, the base layer (ground, text, tabular figures, focus ring, reduced motion), `.type-*` roles, `kbd`, `.ic`, the grain, and every mesh fill: `.mesh-hero`, `.mesh-cover-{0,1,2}`, `.mesh-mark`, `.mesh-empty`, `.mesh-bar`, `.mesh-marker`, `.num-badge`, `.spin`. |
| `web/tailwind.css` | Imports both, maps shadcn-svelte's variables onto NCF roles, adds NCF roles as Tailwind utilities, the NCF radius scale, neutralised stock shadows, the type scale and the `dark:` variant. |
| `web/mesh.ts` | `coverFor(id)` / `coverClass(id)` (the stable cover hash, same as the desktop), `MOTION` durations and curves, `reducedMotion()`. |
| `web/fonts/` | `mona-sans-vf.woff2` + its OFL licence. |

## Setup

1. Copy `design/ncf-mesh/web/` to `src/lib/ncf-mesh/` (keep `fonts/` next to `mesh.css`).
2. `src/app.css` (or shadcn-svelte's `src/routes/layout.css`):
   ```css
   @import "tailwindcss";
   @import "tw-animate-css";
   @import "$lib/ncf-mesh/tailwind.css";   /* or a relative path */
   ```
   Remove the `:root { … }`, `.dark { … }` and `@theme inline { … }` blocks that `shadcn-svelte init` writes; `tailwind.css` replaces them. Keep `components.json` with `baseColor` anything (it is overridden).
3. Dark mode: shadcn-svelte uses `mode-watcher`. Use `<ModeWatcher defaultMode="system" />` in the root layout. It toggles `.dark` on `<html>`; `ncf-tokens.css` reads `.dark` / `.light`. If you want the class set in light mode too, pass `lightClassNames={["light"]}`. Expose System / Light / Dark in Settings → Appearance (default System).
4. Preload the font in `app.html`: `<link rel="preload" href="%sveltekit.assets%/…/mona-sans-vf.woff2" as="font" type="font/woff2" crossorigin>` (or let Vite fingerprint it and preload from the layout).
5. Set `<meta name="theme-color">` per cast to `--void` (#F4F4F5 / #09090B).

## Tailwind vocabulary

- Colours: `bg-void` (page), `bg-panel` (tiles), `bg-panel-2`, `bg-sunken`, `bg-stage`, `bg-side-bg`, `bg-titlebar`, `bg-menu-bg`, `bg-field`, `bg-hover`, `bg-nav-on`, `bg-signal`, `bg-signal-soft`, `text-text`, `text-text-2`, `text-text-3`, `text-signal-hi`, `text-ink`, `border-line`, `border-line-strong`, `border-control-line`, `ring-focus`, `bg-danger`, `text-danger-hi`, `bg-danger-soft`, `bg-tag-soft-1 text-tag-text-1`, `bg-info-soft text-info-text`, `bg-toast-bg text-toast-text`, `bg-tooltip text-tooltip-text`. shadcn names also work: `bg-background` (= stage), `bg-card`, `bg-popover`, `bg-primary text-primary-foreground` (ink), `bg-muted`, `text-muted-foreground`, `bg-accent` (= hover), `bg-destructive`, `border-border`, `border-input`, `ring-ring` (= focus).
- Radii: `rounded-xs` 8, `rounded-sm` 10, `rounded-md` 12, `rounded-lg` 18, `rounded-xl` 22, `rounded-pill`, `rounded-[6px]` for tags/kbd, `rounded-[7px]` mark/marker.
- Shadows: `shadow-ncf-float` (menus, popovers, toasts), `shadow-ncf-lift` (dialogs, palette), `shadow-ncf-btn` (primary), `shadow-ncf-seg` (on segment). `shadow-sm`/`shadow-xs` are blanked; `shadow-md/lg` = float; `shadow-xl/2xl` = lift.
- Type: `text-hero`, `text-title`, `text-number`, `text-tile-title`, `text-dialog`, `text-section`, `text-heading`, `text-body`, `text-label`, `text-chip`, `text-caption`, `text-micro`. The wide cuts need `font-stretch` and tracking too, so prefer the `.type-*` classes from `mesh.css` for display/heading roles (Tailwind v4 has `font-stretch-[112%]` and `tracking-[-0.035em]` if composing by hand).
- Motion: `transition-colors` (150 ms default, ease-out), `duration-100/150/200/300`, `ease-ncf-out`, `ease-ncf-in`. Press: `active:translate-y-px`.
- Breakpoints: `inspector:` (≥1080) and `phone:` (≥760) in addition to Tailwind's defaults.

## Forbidden Tailwind utilities in app code

`bg-gradient-*`, `from-*/via-*/to-*`, `backdrop-blur*`, `blur-*`, palette colours (`bg-zinc-*`, `text-violet-*`, `bg-green-*`…), `shadow-*` on tiles/cards/rows, `animate-bounce`, `animate-ping`, `animate-pulse` (as a status indicator), `rounded-2xl/3xl` expecting other sizes (they are clamped to 22), `font-mono` expecting a mono face (it maps to Mona Sans on purpose), `uppercase` except eyebrows/group labels.

## What not to copy from the concept HTML

- The backdrop blur on the hero secondary button and the scrim.
- "● Synced" in the title bar, the "● Live" chip, `.dot`, `.chip-live` — any status dot.
- The prototype bar above the window (`.proto*`) and the theme-cycling button.
- The screenwriting content and fake people (Sam Reyes, Ben Ito, Crossfire, "1,240 words"). Use actiVIty's real data; never fake metrics.
- System fallback fonts as the look; the Courier Prime script face (only for a typed "page", which actiVIty does not have).
- The concept's window frame (`.window`, `.wc` traffic lights, `--r-win`): a website uses the viewport.
- The dashed empty-state border (superseded by a solid `line` border).
- `box-shadow: var(--shadow-1)` on `.card` (overridden to none).

## Concept class → web kit cheat sheet

| Concept | actiVIty |
|---|---|
| `.tile` | `rounded-lg border border-line bg-panel p-[22px] flex flex-col gap-2.5` |
| `.tile-accent:hover` | `hover:border-line-strong` on a clickable tile |
| `.b-hero.tile` | `.mesh-hero` (+ `.hero-eyebrow`, `.hero-body`, `.hero-primary`, `.hero-secondary`) |
| `.eyebrow` | `.type-eyebrow` |
| `.num` | `.type-number` |
| `.big-title` | `.type-tile-title` |
| `.tile-head h3` | `.type-heading` |
| `.muted` | `text-text-2 m-0` |
| `.link-arrow` | `mt-auto font-semibold text-signal-hi` + "→" |
| `.cover.c1` | `class={coverClass(repo.id)}` |
| `.appmark` | `.mesh-mark.grain` |
| `.progress > div` | `.mesh-bar > span` with `style:width` |
| `.scenes li.on .sn` | `.mesh-marker` |
| `.empty` | `.mesh-empty.grain` + `.mesh-empty-icon` |
| `.btn.btn-primary` | shadcn `<Button>` default variant (see shadcn mapping) |
| `.seg` | shadcn `Tabs` restyled (see shadcn mapping) |
