---
id: colour
title: Colour roles in both casts
tags: [colour, tokens, light, dark, palette, contrast]
related: [principles, mesh, accessibility, tailwind, shadcn]
sources: [source/ncf.toml, source/docs/design-language.md#colour, source/docs/reference/MESH-DESIGN-BRIEF.md#2, source/CHANGELOG.md]
---

# Colour roles in both casts

Two casts, light and dark, share the same role names. Code asks for a role (`var(--panel)`, `bg-panel`), never a hex, so every screen works in both. CSS variable names below are the ones in `web/ncf-tokens.css`. Values are from `source/ncf.toml` (light / dark).

## Grounds and surfaces

| Role (CSS var) | Light | Dark | Use |
|---|---|---|---|
| `--void` | #F4F4F5 | #09090B | The ground behind everything; the page background. Flat, no wallpaper. |
| `--deep` | #FFFFFF | #111113 | Tile and card surface (the Rust "deep"). |
| `--panel` | #FFFFFF | #111113 | Tiles, cards, sections. |
| `--panel-2` | #FFFFFF | #18181B | Raised wells: notes, the update box, secondary-button fill in the concept. |
| `--sunken` | #F4F4F5 | #0C0C0E | Tracks: segmented control, search field, keycaps, progress track, number badges. |
| `--stage` | #FFFFFF | #09090B | The main content area (window body). |
| `--titlebar` | #FAFAFA | #09090B | Top bar. |
| `--side-bg` | #FAFAFA | #09090B | Sidebar and inspector. |
| `--toolbar-bg` | #FFFFFF | #09090B | Toolbar and status bar. |
| `--menu-bg` | #FFFFFF | #18181B | Popovers, menus, dialogs, palette. |
| `--field` | #FFFFFF | #0C0C0E | Input fill. |
| `--lane-bg` | #F4F4F5 | #0C0C0E | Board lane body. |
| `--paper` / `--paper-text` / `--paper-text-2` | #FFFFFF / #17181C / #5A606C | #111113 / #FAFAFA / #A1A1AA | A document "page", only if the product shows one. |

## Lines

| Role | Light | Dark | Use |
|---|---|---|---|
| `--line` | #E4E4E7 | #232327 | Every hairline and tile/card border. |
| `--line-strong` | #D4D4D8 | #34343A | Menu and dialog edges, secondary buttons, the hover border of a clickable tile, the on-segment ring. |
| `--control-line` | #8D8D91 | #64646A | Field outlines, so they reach 3:1 against their ground (moved from the concept's #D4D4D8 / #34343A, which measured about 1.5:1). |
| `--win-line` | #E4E4E7 | #232327 | Window edge. |

## Text

| Role | Light | Dark | Use |
|---|---|---|---|
| `--text` | #09090B | #FAFAFA | Primary. |
| `--text-2` | #52525B | #A1A1AA | Secondary: body under titles, ghost buttons, nav links, labels. |
| `--text-3` | #62626A | #8B8B94 | Tertiary: eyebrows, captions, counts, placeholders. All three meet AA on every surface. |

## The accent is ink

| Role | Light | Dark | Use |
|---|---|---|---|
| `--signal` | #09090B | #FAFAFA | The primary fill, the switch when on, the caret, the focused field border. Concept name `--accent`. |
| `--signal-deep` | #27272A | #FFFFFF | Primary hover. |
| `--signal-hi` | #09090B | #FAFAFA | Accent as text: links, "Open where you left off →". |
| `--signal-soft` | #F4F4F5 | rgba(255,255,255,.08) | Soft wash: selected menu item, palette pick, field focus halo, empty-state icon chip. |
| `--ink` | #FAFAFA | #09090B | Text on the accent ("ink" is light in light mode). |

**Name clash on the web:** `ncf-tokens.css` aliases `--accent` to `signal`; shadcn-svelte's `--accent` is the soft hover fill. `web/tailwind.css` re-points `--accent` to shadcn's meaning. In actiVIty code the ink accent is always `--signal` / `bg-primary`.

## Selection and hover

| Role | Light | Dark | Use |
|---|---|---|---|
| `--hover` | #F4F4F5 | #0C0C0E | Hover fill for ghost buttons, nav links, rows, menu items. |
| `--nav-on` / `--nav-on-text` | #F4F4F5 / #09090B | rgba(255,255,255,.08) / #FFFFFF | Selected nav item, selected row, settings nav. Plus an inset 1px `line` ring. Selection never inverts. |
| `--seg-on` | #FFFFFF | #18181B | The "on" segment. |
| `--switch-off` | #8D8D91 | #64646A | Switch track when off (3:1). |

## Status and feedback

| Role | Light | Dark | Use |
|---|---|---|---|
| `--danger` | #D63339 | #D83C46 | Danger button fill, error border. (Dark moved from #D9404A to pass 4.5:1 with white.) |
| `--danger-hi` | #B0222A | #FF9295 | Danger text: error messages, danger menu item. |
| `--danger-soft` | #FDECEC | rgba(229,72,77,.16) | Danger icon chip in a confirmation. |
| `--on-danger` | #FFFFFF | #FFFFFF | Text on danger. |
| `--ok` / `--ok-text` / `--ok-soft` | #22985F / #1A7148 / #E3F5EC | #3DD68C / #74E8B4 / rgba(61,214,140,.14) | Results only. Never a dot. |
| `--warn` | #7D5300 | #FFD57E | Warning text/icon. |
| `--info-soft` / `--info-text` | #E7EFFF / #2148B8 | rgba(88,150,255,.17) / #A4C4FF | The Info chip. |
| `--focus` | #6E56FF | #9D8CFF | The focus ring. The only violet on a control. |

## Inverted overlays

| Role | Light | Dark | Use |
|---|---|---|---|
| `--tooltip` / `--tooltip-text` | #09090B / #F4F4F5 | #FAFAFA / #09090B | Tooltips are inverted. |
| `--toast-bg` / `--toast-text` | #09090B / #F4F4F5 | #FAFAFA / #09090B | Notices are inverted. |
| `--toast-ok` | #3DD68C | #22985F | The ok icon on a notice uses the other cast's green because the notice is inverted. |
| `--scrim` | rgba(16,18,24,.32) | rgba(0,0,0,.55) | Modal scrim. No blur. |

## Lists: tags, groups, avatars

| Role | Light | Dark | Use |
|---|---|---|---|
| `--tag-soft-1..3` | #EEEBFF, #FFF3D6, #FFE8E1 | rgba(139,124,255,.18), rgba(255,196,64,.15), rgba(255,120,90,.15) | Tag fills: 1 violet ("Night"), 2 amber ("Day"), 3 coral ("Dawn"). |
| `--tag-text-1..3` | #4C3FC4, #7D5300, #A63A1A | #BDB3FF, #FFD57E, #FFAB95 | Matching tag text. |
| `--group-1..6` | #FF3D8B, #6E56FF, #E8552A, #1478B0, #1A7148, #7D5300 | #FF5C9E, #9D8CFF, #FF8A5C, #58A6FF, #3DD68C, #FFD57E | Lane bars and dots for things a person colours. (Light coral moved from #FF6A3D to #E8552A for 3:1.) |
| `--avatar-1..4` | #6E56FF, #C93B60, #1478B0, #B0541A | same | Avatar fills with white initials. |

## Mesh colours

| Role | Light | Dark | Use |
|---|---|---|---|
| `--mesh-0` (m0) | #1B1033 | #140B26 | Deep base under the blobs. |
| `--mesh-1` (m1) | #FF6A3D | #FF5F3D | Coral. |
| `--mesh-2` (m2) | #A855F7 | #B23CFF | Violet. |
| `--mesh-3` (m3) | #2F6BFF | #2F6BFF | Blue. |
| `--mesh-4` (m4) | #FF3D8B | #FF3D8B | Pink. |
| `--cover-base-1..3` | #2F6BFF, #1B1033, #0B1B33 | same | Cover bases. |
| `--cover-a-1..3` | #FF6A3D, #FF3D8B, #22D3A6 | same | Cover first blob (coral, pink, mint). |
| `--cover-b-1..3` | #A855F7, #2F6BFF, #2F6BFF | same | Cover second blob. |
| `--mark-0..2` | #A855F7, #FF6A3D, #2F6BFF | same | App mark: base violet, coral, blue. |

Only `web/mesh.css` reads these. App code never does.

## Contrast

NCF's token tests check every text role on every ground, text on soft washes composited over their grounds, white on every avatar, tag text on tag fills, notices and tooltips, the focus ring and control outlines at 3:1, lane colours at 3:1, and `#FAFAFA` on the hero mesh (sampled under the text, ≥ 4.5:1), in both casts. The values moved to pass are listed in `source/CHANGELOG.md` under "Contrast changes from the reference". You check any new pair you introduce.
