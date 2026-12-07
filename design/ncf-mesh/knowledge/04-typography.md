---
id: typography
title: Type
tags: [typography, fonts, mona-sans, type-scale, case, eyebrow, display, heading]
related: [principles, writing, brand, tailwind]
sources: [source/ncf.toml, source/docs/design-language.md#type, source/docs/reference/MESH-DESIGN-BRIEF.md#3, source/docs/brand.md#fonts]
---

# Type

## The face

One family: **Mona Sans** (GitHub, SIL OFL 1.1, release v2.0.27). The web uses the project's own variable file unchanged: `web/fonts/mona-sans-vf.woff2` (axes `wdth` 75–125, `wght` 200–900, `opsz`), with `font-optical-sizing: none` so it draws like the desktop cuts. Keep `LICENSE-MonaSans-OFL.txt` next to it. The desktop ships six static cuts renamed **NCF Sans** (the licence reserves "Mona" for unmodified files). No system fallback as the design font; no mono face in the interface; figures are tabular everywhere.

| Role | Cut | Use |
|---|---|---|
| Display | wide 112% (`font-stretch: 112%`), 700, tracking −0.035em | Page titles, the hero greeting, big numbers. 24px and up only. |
| Heading | wide 108%, 700, tracking 0 | Tile, section, lane and dialog titles. |
| UI | normal 100%, 500 and 600 | Buttons (600), labels (600), menus (500). |
| Body | normal, 400 | Running text. |
| Keycaps | normal, 500 at 11px | Shortcut keys. |

## The scale

Base 14px / 1.5. Every row is a token (`--type-<use>-size/-line/-weight/-width/-tracking` in `ncf-tokens.css`, `.type-*` classes in `web/mesh.css`, `text-*` sizes in `web/tailwind.css`).

| Use | Size / line | Weight | Width | Tracking | Notes |
|---|---|---|---|---|---|
| hero | 46 / 1.1 | 700 | 112% | −0.035em | Hero greeting. |
| title | 34 / 1.1 | 700 | 115% | −0.02em | Page title. `text-wrap: balance`. |
| number | 40 / 1.0 | 700 | 112% | −0.04em | Big numbers on stat tiles ("1,240"). |
| tile_title | 24 / 1.2 | 700 | 108% | 0 | Large tile title. |
| dialog | 18 / 1.2 | 700 | 108% | 0 | Dialog title (19 in small confirmations). |
| section | 17 / 1.2 | 700 | 108% | 0 | Section heading. |
| heading | 16 / 1.2 | 700 | 108% | 0 | Tile heading ("Your scripts"). |
| lane | 14 / 1.2 | 700 | 108% | 0 | Lane heading; title-bar app name. |
| body | 14 / 1.5 | 400 | 100% | 0 | Running text. |
| button | 14 / 1.2 | 600 | 100% | 0 | sm 13, lg 15. |
| menu | 13 / 1.4 | 500 | 100% | 0 | Menu items (nav links are 14/500). |
| label | 13 / 1.3 | 600 | 100% | 0 | Field labels, segmented controls. |
| chip | 12 / 1.2 | 600 | 100% | 0 | Chips. |
| caption | 12 / 1.4 | 400 | 100% | 0 | Small/captions in `text-3`. |
| eyebrow | 12 / 1.2 | 600 | 100% | +0.04em | UPPER CASE, `text-3`. |
| group | 11 / 1.2 | 600 | 100% | +0.06em | Sidebar group label, UPPER CASE, `text-3`. |
| tag | 11 / 1.2 | 600 | 100% | 0 | Tags, counts. |
| kbd | 11 / 1.0 | 500 | 100% | 0 | Keycaps. |

The status bar uses 12.5px `text-2` with bold numbers in `text`.

## Case

Sentence case everywhere: buttons, labels, menu items, headings, page titles. **Eyebrows and sidebar group labels are the only capitals**; write them in sentence case in the markup and let CSS (`text-transform: uppercase`) raise them. Product names keep their own case (GitHub, NativeCompute, actiVIty).

## Rules of use

- The display style never goes below 24px. Use the heading cut below that.
- One page title (giant) per screen. A title a person typed (a repo name) must fit: shrink to a minimum, then ellipsis.
- Truncate with CSS ellipsis at the rendered width; never cut by character count.
- `font-variant-numeric: tabular-nums` on body so numbers line up in tables and stats.
