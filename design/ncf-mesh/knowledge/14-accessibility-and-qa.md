---
id: accessibility
title: Accessibility and the done checklist
tags: [accessibility, a11y, contrast, focus, keyboard, qa, checklist, testing, responsive]
related: [colour, depth, motion, components-overlays, rules]
sources: [source/AGENTS.md#checking-your-work, source/docs/reference/MESH-DESIGN-BRIEF.md#11]
---

# Accessibility and the done checklist

## Accessibility rules

- WCAG AA for every text/background pair (4.5:1 text; 3:1 for control outlines, the switch track, the focus ring, lane bars). The tokens pass in both casts; any new pair is your job to check.
- `#FAFAFA` hero text reads ≥ 4.5:1 on the hero mesh under the text area (the left-to-right scrim exists for this). Keep hero text on the left half.
- Focus ring on every interactive element via `:focus-visible`: 2px `--focus`, offset 2px, follows the corners. Fields use border + halo instead.
- Every icon-only button: `aria-label` + tooltip "Name · Shortcut".
- Web hit targets ≥ 44px on touch.
- State is said in words, never only by colour or a dot.
- Respect `prefers-reduced-motion`.
- Tab reaches every control; Esc closes overlays; Ctrl/Cmd+K opens the palette; focus returns to the trigger after an overlay closes.

## Checks before calling a screen done (adapted from the brief §11 for the web)

1. **Side-by-side with the reference.** Screenshot the page in both casts at 2× and put it beside `source/docs/reference/{home,components,cards}-{light,dark}.png` at matching sizes. Spacing, radii, weights and colours should be indistinguishable at 100% zoom. "If yours look different, yours are wrong."
2. **Contrast** for every pair you added, in both casts.
3. **Sizes.** At 880×580 nothing clips, overlaps or scrolls sideways; below 1080 the inspector hides; at 375 wide (phone) the layout collapses as in the shell doc.
4. **Keyboard.** Tab reaches every control with a visible ring in both casts; Ctrl/Cmd+K opens the palette; Esc closes overlays.
5. **Tokens only.** `grep -rE "#[0-9a-fA-F]{3,8}\b|rgb\(|hsl\(|oklch\(" src/` finds nothing outside the token and mesh files; no Tailwind palette colours (`zinc-`, `slate-`, `violet-`…); no `backdrop-blur`, `blur-`, `bg-gradient-`, `shadow-` on tiles/cards, `animate-bounce`, `animate-pulse` on status.
6. **No status dots, emoji, fake data.** Every number on screen comes from real data or says it is unknown.
7. **Motion.** Nothing over 300 ms except one ≤ 600 ms page-load reveal and the spinner; no overshoot; reduced-motion snaps.

## Suggested automated checks (web)

- Playwright screenshots of each route in light and dark (`page.emulateMedia({ colorScheme })`) plus a reduced-motion run.
- `@axe-core/playwright` on every route.
- A lint script that runs the grep in step 5 in CI.
