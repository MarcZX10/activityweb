---
id: brand
title: Brand, marks and credit
tags: [brand, logo, mark, favicon, app-icon, maker-line, fonts, licence]
related: [mesh, typography, writing]
sources: [source/docs/brand.md, source/brand/, source/LICENSE]
---

# Brand, marks and credit

## Names

**NativeCompute** is one word with capital N and C (never "Native Compute", "Nativecompute", "NC"); the site is written **nativecompute.net** in running text. The framework is **NCF**. Our product is **actiVIty** (the user's chosen casing; keep it exactly).

## The NativeCompute mark and logos

Four slanted slabs rising into a cloud, in ink. Files in `source/brand/`: `mark.svg` (mark alone), `logo.svg` (ink, for light), `logo-dark.svg` (near-white, for dark), `logo-white.svg` (all white on photos/colour), `app-icon.svg` (mark on the Bento tile). On the web show `logo-dark.svg` with `class="on-dark"` and `logo.svg` with `class="on-light"` and switch by cast.

Rules: clear space ≥ half the mark's height; never recolour, outline, rotate, stretch or add effects; ink #131318 on light, near-white #F3F3F6 on dark.

Use these only if actiVIty is presented as a NativeCompute product or credits NCF. They are NativeCompute's marks, not ours.

## Our app mark on Mesh

On the Mesh branch the title bar shows the **mesh mark** (22px square, radius 7, coral/blue blobs on violet with grain, `.mesh-mark.grain`) instead of an app glyph. An app on `ncf-mesh` should have an icon that is a sibling of the mesh mark (brief §4.2) — e.g. a favicon of the mesh square, optionally with a simple monochrome glyph on it. The older Bento tile (ink square + coral corner glow) belongs to apps built from NCF `main`; don't use it here.

App glyphs in NCF ("drawn marks") are two or three slanted strokes leaning right: one heavy slab (0.21 of the square wide) and one or two thin lines (0.075 wide), feet on y 0.83, heads on y 0.17, lean ≈ 0.22 across per 0.66 up. Example: `slab((0.27, 0.83), (0.49, 0.17))`, `line((0.585, 0.83), (0.805, 0.17))`.

## Maker line

Every NativeCompute app says who made it, quietly, at the foot of its main screen ("Ledger by" + logo, linking to nativecompute.net). On web pages: `<a class="maker" href="https://nativecompute.net">Built with NCF by NativeCompute</a>` in the footer. Include only if the owner wants to credit NCF.

## Fonts and licences

- Mona Sans © 2022 The Mona Sans Project Authors, Reserved Font Name "Mona", SIL OFL 1.1. Keep `web/fonts/LICENSE-MonaSans-OFL.txt` with any copy of the font. The web file is unmodified so it keeps the name Mona Sans.
- NCF itself is MIT (`source/LICENSE`): the vendored docs, tokens and concept in `source/` may be copied with that notice kept.
