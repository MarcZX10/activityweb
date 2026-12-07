---
id: mesh
title: The mesh and the grain
tags: [mesh, grain, gradient, hero, cover, mark, empty-state, progress, marker, colour]
related: [colour, principles, motion, components-display, web-kit]
sources: [source/docs/reference/MESH-DESIGN-BRIEF.md#4, source/docs/design-language.md#the-mesh-and-grain, source/docs/components.md#mesh-and-grain, source/docs/reference/mesh-concept.html]
---

# The mesh and the grain

The mesh is the signature and the only source of colour. Apps call it and never build gradients themselves. On the web, every fill below is a class in `web/mesh.css`.

## Where the mesh may appear

| Where | Web class | Desktop call |
|---|---|---|
| The home hero, ≥250 tall, text #FAFAFA | `.mesh-hero` | `theme::mesh(.., MeshKind::Hero)` |
| A cover for an item, picked from its id | `.mesh-cover.mesh-cover-{0,1,2}.grain` + `coverFor(id)` | `MeshKind::Cover(theme::cover_for(id))` |
| The app mark, 22 square, radius 7 | `.mesh-mark.grain` | `MeshKind::Mark` |
| The glow behind an empty state | `.mesh-empty.grain` | `MeshKind::Empty` via `ui::empty_state` |
| Progress | `.mesh-bar > span` | `theme::gradient_bar` |
| The selected row's number badge | `.mesh-marker` | `theme::marker` |

Nowhere else. The mesh never animates.

## Hero mesh

Layers bottom to top:
1. Base fill `m0`.
2. Four radial blobs, each an ellipse sized to the farthest corner, full colour at the centre fading linearly to transparent at its stop. Paint order: pink `m4` at (2%, 100%) → 50%; blue `m3` at (62%, 92%) → 55%; violet `m2` at (82%, 18%) → 50%; coral `m1` at (18%, 30%) → 52% (top).
3. A legibility scrim: linear left→right, `rgba(9,9,11,.72)` at 0% → `rgba(9,9,11,.25)` at 55% → transparent at 100%.
4. Grain at 0.55 opacity, overlay blend.
5. Content: eyebrow at 75% white, greeting `#FAFAFA`, body at 86% white.

Tile: radius 18, no border, padding 34, min-height 250, content vertically centred. Buttons on the hero: primary is `#FAFAFA` fill with ink text; secondary is `rgba(255,255,255,.12)` fill, `rgba(255,255,255,.35)` 1px border and `#FAFAFA` text. The concept puts an 8px backdrop blur behind the secondary; **don't**: no real blur.

The concept CSS, verbatim:

```css
background: linear-gradient(90deg, rgba(9,9,11,.72), rgba(9,9,11,.25) 55%, transparent),
  radial-gradient(at 18% 30%, var(--m1) 0, transparent 52%),
  radial-gradient(at 82% 18%, var(--m2) 0, transparent 50%),
  radial-gradient(at 62% 92%, var(--m3) 0, transparent 55%),
  radial-gradient(at 2% 100%, var(--m4) 0, transparent 50%),
  var(--m0);
```

## Covers

40×52, radius 8, a white 700 18px initial (display font), grain on top. Three fixed covers, chosen by a stable hash of the item id (FNV-1a 32-bit, mod 3) so an item always keeps its cover:

| Cover | Layers |
|---|---|
| 0 | coral #FF6A3D at (20%, 20%) → 60%; violet #A855F7 at (80%, 80%) → 60%; base blue #2F6BFF |
| 1 | pink #FF3D8B at (80%, 10%) → 60%; blue #2F6BFF at (10%, 90%) → 60%; base #1B1033 |
| 2 | mint #22D3A6 at (30%, 80%) → 60%; blue #2F6BFF at (90%, 10%) → 60%; base #0B1B33 |

## App mark

22×22, radius 7. Coral at (20%, 20%), blue at (80%, 80%), base violet #A855F7, plus grain. The site's favicon/app icon should feel like a sibling of it.

## Empty state

1px `line` border, radius 12, padding 26, content centred. Two soft washes over the tile surface: `m2` at 22% alpha in an ellipse 60%×80% centred at (50%, 0%), and `m1` at 18% alpha in an ellipse 40%×60% at (90%, 100%), both fading to transparent at 70%. Grain at 0.35. An icon chip: 46×46, radius 14, `signal-soft` fill, `signal-hi` icon. (The concept first drew a dashed border; the final Mesh override and the desktop use a solid 1px `line`.)

## Progress bar

8px tall, pill, on a `sunken` track. Fill is a linear gradient left to right: `m3 → m2 → m4 → m1` (blue, violet, pink, coral).

## Selected marker

The number badge of the selected list row: 24×24, radius 7, 135° gradient `m1 → m2`, white 700 11px text. Unselected it is `sunken` with `text-2`.

## Grain

The concept's grain is SVG `feTurbulence` fractal noise: `baseFrequency .85`, `numOctaves 3`, `stitchTiles stitch`, a 220px tile, mapped to white with alpha `1.4·a − 0.35` (`feColorMatrix values='0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 1.4 -.35'`), drawn with `mix-blend-mode: overlay`. Opacity 0.55 on hero, covers and mark; 0.35 on empty states. The web uses exactly this (`.grain::after`). The desktop bakes an equivalent 256px tileable noise into each mesh texture.

## Performance notes for the web

The mesh is static CSS gradients plus one tiny SVG data URL; it costs nothing per frame. Never animate it, never put it under a `transform` loop, never re-render it with JS. If a canvas or WebGL mesh is ever considered: no — that is "building gradients yourself" and animation-prone.
