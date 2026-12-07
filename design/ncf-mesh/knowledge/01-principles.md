---
id: principles
title: Mesh & Grain, the idea
tags: [principles, overview, look, rules]
related: [colour, mesh, typography, depth, motion, rules]
sources: [source/docs/design-language.md, source/docs/reference/MESH-DESIGN-BRIEF.md#1, source/AGENTS.md]
---

# Mesh & Grain, the idea

## What the look is

On the `ncf-mesh` branch NativeCompute looks like **Mesh & Grain** (the concept is called "Gradient Mesh and Grain", internally "Blackline Mesh"). Controls are crisp, quiet and black-and-white: ink on white in light, white on near-black in dark. The only colour is a soft, grainy mesh-gradient light, kept for the few places that deserve it. Everything on screen is there to be read or used. The stated aim: the product should look like it belongs to the same family as the best developer tools of 2024–2026.

## The five rules

1. **Monochrome controls.** Primary is ink (`#09090B` with white text in light, `#FAFAFA` with ink text in dark). Nothing interactive is coloured except danger (red) and the focus ring (violet).
2. **Colour is light, not paint.** Colour comes only from the mesh: four soft radial blobs (coral, violet, blue, pink) over a deep base with fine grain. Only on the hero, covers, the app mark, empty states, progress bars and the selected marker. "If anything else wants colour, the answer is no."
3. **Hairlines, not shadows.** Flat surfaces (white / graphite) with a 1px `line` border. Tiles and cards have no shadow. Only floating things (menus, dialogs, palette, toasts, the window) have one.
4. **Wide, bold type.** Mona Sans everywhere. Titles, headings and numbers use the wider cuts (108–115%) at 700 with tight tracking; body uses normal width.
5. **Quiet motion.** 100–200 ms, ease-out, nothing bounces. Buttons nudge down 1px when pressed. Reduced-motion turns it off.

## Where the truth lives

- `source/ncf.toml`: every colour, size, radius, shadow and duration. "If this page and the file ever disagree, the file is right."
- `source/docs/reference/MESH-DESIGN-BRIEF.md` and `source/docs/reference/mesh-concept.html`: the brief and the interactive HTML concept the look was built from. The concept "is the source of truth for every value". Its screenshots are `source/docs/reference/{home,cards,components}-{light,dark}.png`.
- `source/AGENTS.md`: the Do / Never contract for agents.
- The concept was drawn for a screenwriting app. Copy the **design language**, not the screenplay content.

## Web versus desktop on this branch

NCF ships a Rust/egui desktop crate and a no-build web kit. On `ncf-mesh` only the desktop follows Mesh; `web/ncf.css`, the web gallery and the panel keep the older v0.5.1 look (frosted header pill, Bento tiles), and NCF says not to mix the two in one product. The generated `web/ncf-tokens.css` **does** carry the Mesh values. So for a Mesh website (actiVIty) the rebuild path is: Mesh tokens (`web/ncf-tokens.css`) + the concept's HTML/CSS (`mesh-concept.html`) as the component reference + the desktop component specs in `docs/components.md` for sizes and states. That is what `web/` in this knowledge base packages. Do not pull classes from NCF's old `ncf.css` (`.btn--primary`, `.site-header`, `.find-btn`, `.tray`, Bento).
