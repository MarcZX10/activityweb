---
id: components-overlays
title: Components, overlays (dialogs, confirmation, settings, command palette, toasts)
tags: [components, dialog, modal, confirmation, settings, command-palette, toast, notice, scrim, keyboard]
related: [depth, motion, writing, accessibility, shadcn]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#7, source/docs/components.md#notices-and-confirmation, source/docs/components.md#command-palette, source/docs/reference/mesh-concept.html]
---

# Components: overlays

## Scrim

`scrim` colour (`rgba(16,18,24,.32)` light, `rgba(0,0,0,.55)` dark), fixed, full screen. **No blur** (the concept's 2px backdrop blur is explicitly not copied).

## Dialog

- Centred, `width: min(680px, 100vw - 32px)` (small: 420), `max-height: calc(100vh - 40px)`, radius 22, `menu-bg` (dialog-bg), 1px `line-strong` border, `shadow` (lift).
- Header: padding 16 / 18, 1px `line` underneath, a heading-cut 700 18px title, a close icon button (tooltip "Close · Esc").
- Body: padding 20.
- Footer: padding 14 / 18, 1px `line` above, buttons right-aligned with 10px gaps, primary last.
- Esc, the scrim and the close button all close it. Focus is trapped inside and returns to the trigger.
- Motion: scrim and box fade in 150 ms.

## Confirmation

- Small dialog (420). Body is a column, gap 8: a 44px danger icon chip (radius 14, `danger-soft`, `danger-hi` icon), the question as the title (19px, margin-top 6), one sentence on what will be lost.
- Footer: Cancel (ghost), then a danger button that names the thing ("Delete repo").
- Esc always cancels. **Enter never confirms a danger ask**; on a non-danger confirmation Enter answers yes.
- Grows from 97% to 100% while fading in (200 ms).
- Ask only before something that loses work or is hard to undo.

## Settings

Inside a dialog: a 150px left nav (items 36 tall, padding 0 12, radius 8, 600 13px `text-2`; hover `hover`; selected `nav-on` + `nav-on-text`), 20px gap, rows on the right. Rows: label + one-line caption on the left, the control (switch, select, segmented) on the right; padding 14 0; `line` between; last row no border. Default sections: Appearance (System / Light / Dark, default System), About.

## Command palette (Ctrl/Cmd+K)

- A dialog 620 wide (`min(620px, 100vw - 32px)`), placed 18% from the top.
- Input row: padding 14 / 16, search icon, 1px `line` underneath; borderless 500 16px text, placeholder in `text-3`.
- Results: padding 8, gap 2, max-height 330, scroll. Items 42 tall, padding 0 12, radius 8, gap 12, 500 14px; a 70px small category column on the left (`text-3`). Hover and the keyboard pick use `signal-soft`.
- Empty: padding 18, "Nothing matches."
- Footer: padding 10 / 16, 1px `line` above, 12px `text-3` key hints with keycaps: "↑↓ Move · Enter Open · Esc Close".
- Matching: every typed word must appear in group or label (case-insensitive). Rank: labels starting with the query, then labels where every word starts a word, then the rest; ties keep source order.
- Keys: ↑/↓ move and wrap, Enter runs, Esc or a scrim click closes, Tab stays inside. Hover selects; click runs.
- Built-in app entries: Open settings, Switch to light/dark, About.

## Notices (toasts)

- Bottom right, 20px from the edges (respect safe-area insets), stacked upward with 8px gaps, z above dialogs.
- `toast-bg` fill, `toast-text`, radius 12, `shadow-float`, 500 weight, padding 8 8 8 14, gap 10.
- A tone icon (`check` in `toast-ok`, `warning` in `warn`, `info`), the title, the body; an optional ghost action on the right ("Undo", "Open") with `color: inherit; opacity: .8`.
- Motion: in over 200 ms ease-out rising 8px; leaves on its own after a few seconds, fading and dropping 6px over 300 ms.
- Kinds: info ("say"), done ("ok"), offer (with an action), warning ("warn"). `role="status"` / `aria-live="polite"`.

## Tray (web)

NCF's web kit has a slide-over tray; its look is the old v0.5.1 one. If actiVIty needs a side panel for repo detail, build it as a Mesh surface: `menu-bg`, 1px `line-strong` on its open edge, `shadow` (lift), no blur, slides in 300 ms ease-out (transform only).
