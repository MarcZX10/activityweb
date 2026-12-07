---
id: depth
title: Space, shape and depth
tags: [spacing, radius, shadow, depth, layout, grid, tokens]
related: [principles, shell, components-display, tailwind]
sources: [source/ncf.toml, source/docs/design-language.md#space-shape-and-depth, source/docs/reference/MESH-DESIGN-BRIEF.md#5]
---

# Space, shape and depth

## Spacing

The 4/8 grid: `--s-1` 4, `--s-2` 8, `--s-3` 12, `--s-4` 16, `--s-6` 24, `--s-8` 32, `--s-12` 48, `--s-16` 64, `--s-24` 96, `--s-32` 128.

Named layout values (`--l-*`):

| Where | Value |
|---|---|
| Home/page padding | 28 (16 on phones) |
| Tile grid gap | 18 |
| Tile padding / internal gap | 22 / 10 |
| Hero padding / min height | 34 / 250 |
| Sidebar padding (y / x) | 14 / 12 |
| Toolbar padding (y / x) | 10 / 16 |
| Inspector padding and gaps | 14 |
| Dialog header / footer padding | 16×18 / 14×18 |
| Dialog body padding | 20 |
| Settings rows | 14 vertical, separated by `line` |
| Row padding / gap | 10 / 12 |
| Field grid | auto-fit columns ≥ 220, gaps 16 |
| Board lanes | ≥ 220 wide, gaps 16 |
| Control heights | sm 32, md 38, lg 46 |
| Menu | min 230 wide, items 34 tall |
| Dialog widths | 680, small 420; palette 620 |

## Radii

| Token | Value | Elements |
|---|---|---|
| `--r-xs` | 8 | Nav items, menu items, palette items, tooltips, covers, settings nav items |
| `--r-sm` | 10 | Buttons, inputs, selects, search trigger, icon buttons |
| `--r` (md) | 12 | Segmented control (inner segments 9), menus, notes, list rows, cards in lanes, toasts, update box, empty state |
| `--r-lg` | 18 | Tiles, lanes, sections, the hero |
| `--r-xl` | 22 | Dialogs, the command palette |
| `--r-pill` | 999 | Chips, switches, progress, avatars, count badges |
| fixed 6 | 6 | Tags, keycaps |
| fixed 7 | 7 | App mark, selected marker / number badge |
| fixed 14 | 14 | 44–46px icon chips (empty state, danger confirmation) |
| window 20, page 10 | | Only if the product draws a window frame or a document page |

Nothing off this scale. In Tailwind: `rounded-xs` 8, `rounded-sm` 10, `rounded-md` 12, `rounded-lg` 18, `rounded-xl` 22, `rounded-pill`.

## Shadows

| Token | Light | Dark | Use |
|---|---|---|---|
| `--shadow-rest` | 0 1 2 rgba(16,24,40,.05) | 0 1 2 rgba(0,0,0,.3) | Rarely. Removed from cards. |
| `--shadow-float` | 0 10 30 rgba(16,24,40,.12) | 0 12 30 rgba(0,0,0,.45) | Menus, popovers, toasts. |
| `--shadow` (lift) | 0 24 70 rgba(16,24,40,.22) | 0 24 70 rgba(0,0,0,.6) | Dialogs, the command palette. |
| `--shadow-win` | 0 30 80 rgba(0,0,0,.08) | 0 30 80 rgba(0,0,0,.5) | A window frame, if drawn. |
| `--shadow-btn` | 0 1 2 rgba(0,0,0,.2) | 1px ring rgba(255,255,255,.1) | The primary button. |
| `--shadow-seg` | 0 1 2 rgba(16,24,40,.1) + 1px ring rgba(16,24,40,.04) | 0 1 2 rgba(0,0,0,.4) | The on segment. |
| `--shadow-page` | 0 1 3 rgba(16,24,40,.07) + 0 12 32 rgba(16,24,40,.06) | 0 1 3 rgba(0,0,0,.4) | A document page (with a 1px `line` border). |

**Hairlines, not shadows**: tiles, cards, rows and sections never get one. `web/tailwind.css` makes Tailwind's `shadow-xs`/`shadow-sm` draw nothing so stock shadcn-svelte components comply.

## No glass, flat ground

No frosted chrome; every bar is solid with a hairline. Anything that used to be "glass" draws a solid `menu-bg` with a `line-strong` edge and `shadow-float`. The page ground is flat `void`; no wallpaper washes.

## Focus ring geometry

2px `--focus`, 2px outside the element (`outline-offset: 2px`), following its corners. A pointer press hides it; the keyboard brings it back (`:focus-visible`). Fields use a different focus: border turns `signal` + a 3px `signal-soft` halo.
