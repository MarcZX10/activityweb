---
id: components-display
title: Components, display (tiles, rows, chips, tags, avatars, board, notes, empty state, progress, icons)
tags: [components, tile, card, row, list, chip, tag, badge, avatar, board, lane, note, empty-state, progress, update-box, icons, stat]
related: [mesh, depth, shell, components-actions, writing, activity]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#7, source/docs/components.md#surfaces, source/docs/components.md#chips-tags-and-figures, source/docs/reference/mesh-concept.html]
---

# Components: display

## Tile

- `panel` fill, 1px `line` border, radius 18, padding 22, `flex-direction: column`, gap 10, **no shadow**, `min-width: 0`.
- A clickable tile (an `<a>`) gets a `line-strong` border on hover. Nothing lifts.
- Inside, top to bottom: eyebrow → big title (24, heading cut) or big number (40, display cut) → muted line (`text-2`) → optional progress bar → a link-arrow line pushed to the bottom (`margin-top: auto`, 600, `signal-hi`: "Open where you left off →").
- Tile header: an h3 (16px heading cut) on the left and a small ghost button ("View all") on the right, `justify-content: space-between`.
- Tiles hold no colour fill. Only the hero tile is a mesh.

## Stat tile and figures

- Stat tile: eyebrow ("This week"), big number (`type-number`: 40/1, 700, 112%, −0.04em, margin-top 4), muted unit line ("words written").
- Figure in a status line: a bold number and a plain unit ("**117** words"), no pill.
- Numbers are real. Never show a made-up metric; when a value is unknown say so in words ("Not measured yet").

## Row (list item)

- Grid `auto 1fr auto`: [leading visual] [title + caption] [trailing chip/tag/text/action]; gap 12; padding 10; radius 12; hover `hover`.
- Title bold (600) and truncated with ellipsis; caption 12px `text-3` ("19 pages · 30 scenes · 2h ago").
- Leads: a mesh cover (40×52), a number badge (24, radius 7, `sunken` / `text-2`), an avatar (30), or an icon.
- Selected row: `nav-on` fill + `inset 0 0 0 1px var(--line)`; its number badge becomes the gradient marker.
- List: flex column, gap 6 (scene list gap 4).
- People row: 30px avatar, bold name, small caption below, gap 10–12.

## Chips

- 24 tall, padding 0 9, pill, 600 12px.
- Neutral: transparent fill, 1px `line` border, `text-2`.
- Info: `info-soft` fill, `info-text`, no border.
- A chip labels data a person can act on (a draft name, a branch, a revision colour). Never a pill on static text.
- **No "● Live" chip, no dot.** Say state in words.

## Tags

- 20 tall, padding 0 7, radius 6, 600 11px.
- Hue pairs: 1 violet (`tag-soft-1`/`tag-text-1`), 2 amber, 3 coral. `None` tone: `sunken` + `text-2`.
- For categories a person assigns (language, topic, type).

## Avatar

30px circle, 700 11px white initials, fill from `avatar-1..4` (pick stably from the id). Real people only.

## Board: lanes and cards

- Lanes: equal columns ≥ 220, gap 16. Lane header: a group-colour marker (concept: 10px dot; desktop: 3×14 bar) + 14px heading-cut name, count right-aligned in `text-3` 500. A small bar is preferred over a dot.
- Lane body: padding 8, radius 18, `lane-bg`, gap 10, min-height 120.
- Card: padding 14, radius 12, `panel` (dark: `#18181B` card-bg in the concept), 1px `line`, **no shadow**, gap 6. Inside: small number (11px 700 `text-3`), bold title, 13px `text-2` line, optional tag (`align-self: flex-start`). Dragging: 50% opacity.

## Note / comment

Flex row, gap 10, padding 12, radius 12, `panel-2`, 1px `line`: avatar, then bold name, text (paragraph margin 4), small time.

## Update box (long task)

`panel-2`, 1px `line`, radius 12, padding 14, gap 10: title left, version/progress in small text right ("0.5.2 · 64%"), the gradient progress bar underneath. Good template for "Syncing 42 repos · 64%".

## Progress

8px pill, `sunken` track, mesh gradient fill (`.mesh-bar`). Give it `role="progressbar"` with `aria-valuenow`.

## Empty state

`.mesh-empty.grain`: centred column, gap 8, padding 26, radius 12, `line` border, the two soft washes. A 46px icon chip (radius 14, `signal-soft`, `signal-hi` icon), a title that says the state, one line that says how to change it, one primary button. "No repos tracked yet" / "Add a GitHub repo and its stats show up here." / [Add repo]. A search with no results gets a caption ("Nothing matches."), not a panel.

## Icons

- 18px (16 in small controls), line style, stroke 1.8, round caps and joins, `fill: none`, `stroke: currentColor`. Only a full star may be filled. Never mix in filled icon sets.
- They take the colour of the text beside them.
- `lucide-svelte` (shadcn-svelte's default) matches this style when set to `stroke-width="1.8"` and `size={18}`.
- Concept SVG paths are listed in `knowledge/17-icons.md`.

## Section label and separator

Section label: an eyebrow-style label grouping rows on a long page or in settings, worded like a place ("Where things live", "Tracking", "Appearance"). Separator: 1px `line`.

## Spec / facts list

Label–value pairs (`<dl>`): label `text-3` 12–13px, value `text` with tabular figures; rows separated by `line`.
