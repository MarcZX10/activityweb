---
id: components-inputs
title: Components, inputs (fields, search, select, switch, slider)
tags: [components, input, field, form, search, select, switch, toggle, slider, validation, error]
related: [components-actions, writing, accessibility, shadcn]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#7, source/docs/components.md#inputs, source/docs/reference/mesh-concept.html]
---

# Components: inputs

## Field

- Input: 38 tall, radius 10, `field` fill, 1px `control-line` border (concept: `line-strong`; tokens moved it to `control-line` for 3:1), 500 14px `text`, padding 0 12.
- Focus: border `signal`, `box-shadow: 0 0 0 3px var(--signal-soft)`, no outline ring.
- Label: 600 13px `text-2`, 6px above. Always a visible label; the placeholder is only a format example ("Name this repo", never "Enter…").
- Optional hint below: 12px `text-3`.
- Error: border `danger` (+ `danger-soft` halo when focused), a 12px `danger-hi` message below that says how to fix it ("Add the part after @, like sam@studio.com"; "That is not a GitHub repo. Use owner/name, like sveltejs/kit"). Mark `aria-invalid="true"` and connect the message with `aria-describedby`.
- Field grid: `grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px`.
- Inline field (label beside control): flex, gap 10, 600 13px `text-2`.

## Search field

Icon inset 12px from the left (`text-3`), text padding-left 38, keycap inset 10px from the right (padding-right ~70), full width. Hint: "Filter repos · Ctrl+F" style.

## Select

Looks like an input with a chevron at the right (padding-right 30). Opening shows the menu (see menus). For "Sort **Newest** ⌄" style, use the dropdown trigger instead.

## Text area

Same border, fill, radius and focus as the input; padding 10 12; 14/1.5 body text.

## Switch

- 44×26, pill. Off track `switch-off`, on track `signal`. Transition 150 ms.
- Knob 20px, inset 3 (top/left 3; on: left 21), white when off, `ink` when on, `box-shadow: 0 1px 3px rgba(0,0,0,.25)`.
- `role="switch"` + `aria-checked`. Applied at once (no save button).
- In a list it always sits on a settings row with a label and optional one-line caption; the whole row is clickable. Name it for the on state ("Show forks", not "Hide forks").

## Slider

Native range with `accent-color: var(--signal)`, ~160 wide. Show the value in the label.

## Checkbox / radio (web interpretation)

NCF's Mesh concept has no checkbox; prefer a switch for on/off settings and the segmented control for one-of-few. If a checkbox is needed (multi-select in a table), draw it monochrome: 16px, radius 4 is off-scale, so use radius 6 (the tag/kbd radius), `control-line` border, checked = `signal` fill with `ink` check, focus ring as usual.
