---
id: components-actions
title: Components, actions (buttons, segmented control, menus, tooltips, keycaps)
tags: [components, button, segmented-control, tabs, menu, dropdown, tooltip, keycap, kbd, spinner]
related: [colour, depth, motion, writing, shadcn, components-inputs]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#7, source/docs/components.md#buttons, source/docs/reference/mesh-concept.html]
---

# Components: actions

Unless noted: focus is the 2px `focus` ring 2px out; pressed nudges 1px down; transitions are 150 ms.

## Buttons

| Size | Height | Side padding | Text | Icon |
|---|---|---|---|---|
| sm | 32 | 12 | 13 / 600 | 16 |
| md (default) | 38 | 16 | 14 / 600 | 18 |
| lg | 46 | 22 | 15 / 600 | 18 |

Radius 10, 8px icon gap, `white-space: nowrap`, 1px transparent border, `transition: background .15s, box-shadow .15s, transform .1s, border-color .15s`.

| Variant | Fill | Border | Text | Hover |
|---|---|---|---|---|
| Primary | `signal` + `shadow-btn` | none | `ink` | `signal-deep` |
| Secondary | `panel` (surface) | `line-strong` | `text` | `hover` fill |
| Ghost | none | none | `text-2` | `hover` fill, `text` |
| Danger | `danger` | none | `on-danger` (white) | 10% deeper (desktop) / concept `brightness(1.08)`; keep white text ≥ 4.5:1 |

- **One primary per screen.** Primary = the action the screen exists for.
- **Icon-only**: 38 square (sm 32), `text-2`, hover `hover` + `text`. Must have a tooltip "Name · Shortcut" and `aria-label`.
- **Disabled**: 45% opacity, `cursor: not-allowed`, no nudge.
- **Busy**: a 14px spinner (2px `line-strong` ring with a `signal` top arc, 0.8 s linear) + the verb ending in "…" ("Syncing…"); ignores clicks; `cursor: progress`.
- **Danger** only inside a confirmation, and it names the action ("Delete repo"), never "OK".
- Full-width variant (`width: 100%`) for the sidebar primary.

## Segmented control (view switch)

- Track: `inline-flex`, padding 3, gap 2, radius 12, `sunken` fill, 1px `line` border.
- Segments: 32 tall (sm 28), padding 0 14 (sm 0 11), radius 9, 600 13px `text-2`, 6px icon gap. Hover: `text`.
- On segment: `seg-on` fill, `text`, `box-shadow: 0 0 0 1px var(--line-strong)` (plus `shadow-seg`).
- Full-width variant: segments share the width equally.
- Count badge inside a segment: 11px 700, `signal` fill, `ink` text, pill, padding 3 / 6.
- Use for two to five views of the same thing (e.g. "Overview · Commits · Releases"). `role="tablist"` / `role="tab"` / `aria-selected`.

## Dropdown and menus

- Trigger: a secondary small button "Key **Value** ⌄", key in `text-3` 500, value bold, chevron icon. `aria-haspopup="menu"`, `aria-expanded`.
- Menu: min 230 wide (max ~320), padding 6, gap 2, radius 12, `menu-bg`, 1px `line-strong` border, `shadow-float`, opens 6px below the trigger (right-aligned variant for triggers at the right edge).
- Items: 34 tall, padding 0 10, radius 8, 500 13px `text`, keycap on the right (`justify-content: space-between`, gap 16). Hover `hover`. Selected: `signal-soft` fill + `signal-hi` text (+ a check icon on desktop). Danger item: `danger-hi` text, placed last after a separator. Disabled item stays visible, greyed.
- Separator: 1px `line`, margin 4px 6px.
- Select: looks like an input (38, radius 10) with a small chevron on the right (padding-right 30).

## Tooltips

8px below the target (flip above near the bottom edge), `tooltip` fill, `tooltip-text`, 500 12px, padding 7 / 9, radius 8, no wrap. Text: the action name, then the shortcut after a middle dot: "Settings · Ctrl+,", "Close · Esc". No full stops. Wait for a hover delay; show on keyboard focus too.

## Keycaps

`<kbd>`: 500 11px, padding 3 / 6, radius 6, `sunken` fill, `text-2`, 1px `line` border, no wrap. Show the platform's keys: "Ctrl K" on Windows/Linux, "⌘K" (or "Cmd K") on Mac. Mona Sans has no ⌘/⌥ glyph in the desktop subset; the web variable font may — check, otherwise spell "Cmd".

## Spinner

The one loading indicator. 14px circle, `border: 2px solid var(--line-strong)`, `border-top-color: var(--signal)`, `animation: spin .8s linear infinite`. The only looping motion. For whole-page loading, prefer a skeleton-free calm state: show the frame and the words "Loading repos…".
