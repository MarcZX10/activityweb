---
id: motion
title: Motion
tags: [motion, animation, easing, duration, reduced-motion, gsap, svelte-motion]
related: [principles, components-overlays, web-kit]
sources: [source/docs/motion.md, source/docs/reference/MESH-DESIGN-BRIEF.md#8, source/ncf.toml]
---

# Motion

Motion confirms that something happened. It is quiet: 100 to 200 ms, ease-out, nothing bounces, and the mesh never moves.

## Durations

| Token | CSS | Use |
|---|---|---|
| fast 100 ms | `--m-100` | Colour changes on small controls, press states. |
| quick 150 ms | `--m-150` | Hover fills, tabs and segments changing, borders on hover, switch knob. |
| base 200 ms | `--m-200` | Tooltips, menus opening, toasts arriving. |
| slow 300 ms | `--m-300` | Trays, settings window, page transitions, toasts leaving. |
| press 100 ms | `--m-press` | The 1px downward nudge on a pressed button. |
| toast in / out | `--m-toast-in` 200 / `--m-toast-out` 300 | Notices rising in and dropping out. |
| spin 800 ms | `--m-spin` | One turn of the busy spinner (linear, the only loop). |
| blink 1100 ms | `--m-blink` | The caret (`steps(1)`). |

Nothing runs longer than 300 ms, except a page-load reveal on the web (up to 600 ms) and continuous indicators while work runs.

## Easing

- Ease-out for everything that arrives: `cubic-bezier(0.16, 1, 0.3, 1)` (`--ease-out`).
- Ease-in for things that leave: `cubic-bezier(0.7, 0, 0.84, 0)` (`--ease-in`).
- No overshoot, spring, back, elastic or bounce easings. (NCF keeps `pop`, `spring_to`, `bounce_in` only for an older app on `main`; Mesh never uses them.)

## What moves

| Event | Motion |
|---|---|
| Hover on a button | Fill cross-fades to its hover colour (150 ms). |
| Press on a button | Moves down 1px (`transform: translateY(1px)`, 100 ms). Disabled: no nudge. |
| Hover on a row, nav link, menu item | `hover` fill fades in (150 ms). Cards have no shadow, so nothing lifts. |
| Tab / segment change | The selected fill fades across (150 ms). |
| Switch | Knob slides 150 ms. |
| Menu / tooltip open | Fade in 200 ms (web tooltips may rise 4px). |
| Dialog and palette | Scrim and box fade in (150 ms). |
| Confirmation | Grows 97% → 100% at the centre while fading in (200 ms) over a scrim. |
| Settings window | Scrim fades in; window grows 97% → 100% while fading in (300 ms). |
| Notice | Rises 8px and fades in at the bottom right (200 ms ease-out); leaves on its own after a few seconds, dropping 6px as it fades (300 ms). |
| Busy button | 14px spinner turns (0.8 s linear). |
| Caret | 1.1 s step blink. |

On the web only `transform` and `opacity` animate. Never animate layout, colour on large areas, blur, or the mesh.

## Turning it off

`prefers-reduced-motion: reduce` snaps everything to its end state (`web/mesh.css` kills transitions and animations). Scripts check `reducedMotion()` from `web/mesh.ts` (or `NCF.reduceMotion` in NCF's own JS). If the site adds an Animations switch in settings, it must do the same.

## Using Svelte transitions, Motion or GSAP (web interpretation)

Not from NCF: how its motion rules apply to the libraries in actiVIty's stack. The stack allows Motion and/or GSAP. They must obey the same budget:
- Svelte: `fade`/`fly` with `duration` from `MOTION` in `web/mesh.ts` and `easing` `cubicOut`-like; e.g. toast `fly({ y: 8, duration: 200 })` in, `fly({ y: 6, duration: 300 })` out.
- Motion (motion.dev): `animate(el, { opacity: [0, 1], y: [8, 0] }, { duration: 0.2, ease: [0.16, 1, 0.3, 1] })`. Never `type: "spring"` with bounce.
- GSAP: `gsap.from(el, { y: 8, opacity: 0, duration: 0.2, ease: CustomEase or "power3.out" })`. No `elastic`, `back`, `bounce`. No ScrollTrigger parallax on the mesh. Wrap all in `gsap.matchMedia()` with a `(prefers-reduced-motion: no-preference)` condition.
- Number tickers for stats: allowed only as a single ≤600 ms page-load reveal, ease-out, never looping, and the final number must be the real one immediately for screen readers (`aria-live` off, real value in the DOM).
