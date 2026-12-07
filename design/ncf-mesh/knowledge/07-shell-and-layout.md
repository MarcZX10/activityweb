---
id: shell
title: The shell and page layout
tags: [layout, shell, titlebar, sidebar, toolbar, inspector, status-bar, home-grid, responsive, navigation]
related: [depth, components-actions, components-display, components-overlays, activity]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#6, source/docs/design-language.md#the-window-shell, source/docs/components.md#window-shell, source/docs/reference/mesh-concept.html]
---

# The shell and page layout

Mesh replaces floating glass pills with a classic, solid, hairline-divided shell. Each region has its own fill with 1px `line` hairlines between. For a website, the "window" is the viewport: no window frame, no window buttons.

```
┌──────────────────────── title bar 52 ────────────────────────┐
│ [mark] AppName / Crumb    [ ⌕ Search or jump to…   Ctrl K ]  │
├────────────┬─────────────────────────────────────────────────┤
│ sidebar 232│ toolbar (per screen, optional)                  │
│            ├───────────────────────────────────┬─────────────┤
│ [+ Primary]│                                   │ inspector   │
│ nav links  │   stage                           │ 300         │
│ GROUP      │                                   │ (optional)  │
│ nav links  │                                   │             │
│ ────────── ├───────────────────────────────────┴─────────────┤
│ Settings   │ status bar 38 (optional)                        │
└────────────┴─────────────────────────────────────────────────┘
```

## Title bar

- 52px tall, `titlebar` fill, 1px `line` underneath, 14px side padding, 10–12px gaps.
- Left: the mesh app mark (22px), the app name in wide 700 at 14px, a breadcrumb in `text-3` 13px with a `/` separator in `line-strong` (10px after it). Crumb truncates with ellipsis.
- Centre: the search trigger. Grows up to 380 wide, 34 tall, radius 10, `sunken` fill, `line` border, `text-3` 13px 500 placeholder ("Search or jump to…"), search icon left (padding 0 10 0 12, gap 10), keycap right (Ctrl K / ⌘K). Hover: border `line-strong`, text `text-2`. It opens the command palette.
- Leave out the concept's "● Synced" dot. Sync state in words, in the status bar or settings.

## Sidebar

- 232px wide, `side-bg`, 1px `line` on its right, padding 14 / 12, 6px gaps.
- Top: the screen's primary button, full width, 10px below it.
- Nav links: 38 tall, padding 0 10, radius 8, gap 10, an 18px icon + 14px 500 label in `text-2`, optional count (11px 600 `text-3`) right-aligned. Hover: `hover` fill, `text`. Selected: `nav-on` fill, `nav-on-text`, plus `box-shadow: inset 0 0 0 1px var(--line)`. 2px between links.
- Group labels: 11px 600 upper case +0.06em `text-3`, margin 12 / 10 / 4.
- Footer pushed to the bottom (`margin-top: auto`): 1px `line` above (padding-top 10, stops at the side padding), a Settings link, then the account row (30px avatar, bold name, small caption). Signed out: no account row.

## Toolbar

`toolbar-bg`, 1px `line` underneath, padding 10 / 16. Two groups with 8px gaps: a segmented view switch (small) on the left, actions on the right, at most one primary.

## Stage and page header

The stage (`stage` fill) has no padding of its own; pad pages with 28. Content may cap at ~1100px and sit left. Every main screen opens the same way: an eyebrow breadcrumb ("actiVIty / 42 repos"), a giant title that fits its space, and the one primary action on the right.

## Inspector

300 wide, `side-bg`, 1px `line` on its left, padding 14, 14px gaps; a full-width segmented control at the top switches its panes. Hidden below 1080px wide (move its content into the stage).

## Status bar

38 tall, `toolbar-bg`, 1px `line` above, padding 0 16, 18px gaps, 12.5px `text-2` with **bold** figures in `text`. The right-aligned part is for state in words ("Synced 2 minutes ago").

## Home grid

4 columns, 18px gaps, padding 28:
- Row 1: the hero, spanning all 4.
- Row 2: the featured "continue" tile (2 columns), then two stat tiles.
- Row 3: the main list (3 columns), then a side tile.

Keep the rhythm, adapt the content: hero → one focus tile plus two numbers → list plus side.

```css
grid-template-columns: repeat(4, minmax(0, 1fr));
grid-template-areas: "hero hero hero hero" "cont cont stat stat2" "list list list side";
```

## Responsive

- ≤1080px: hide the inspector; home grid drops to two columns: `"hero hero" "cont cont" "stat stat2" "list list" "side side"`.
- ≤760px: sidebar hidden (replace with a menu), search trigger collapses to its icon, page padding 16, settings nav becomes a wrapping row, component sections single column.
- Web hit targets ≥ 44px on touch.
