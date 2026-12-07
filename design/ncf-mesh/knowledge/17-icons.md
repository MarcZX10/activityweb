---
id: icons
title: Icon set from the concept
tags: [icons, svg, lucide, components]
related: [components-display, components-actions]
sources: [source/docs/reference/mesh-concept.html, source/docs/components.md#icons, source/docs/reference/MESH-DESIGN-BRIEF.md#7]
---

# Icon set from the concept

## Style

18px box (16 in small controls), `viewBox="0 0 24 24"`, outlines only, stroke 1.8, round caps and joins, `fill="none"`, `stroke="currentColor"`. They take the colour of the text beside them. Only a full star may be filled. CSS: `.ic` in `web/mesh.css`.

With shadcn-svelte, use `@lucide/svelte` (its default icon set, same 24-grid outline style) at `size={18}` and `strokeWidth={1.8}`. Don't mix in filled or duotone sets.

## Paths

Every icon the Mesh concept draws, with the label it sat beside. Paste the inner markup into `<svg class="ic" viewBox="0 0 24 24" aria-hidden="true">…</svg>`.

| Name | Inner SVG | Nearest Lucide |
|---|---|---|
| theme (moon) | `<path d="M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z"/>` | Moon |
| search | `<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>` | Search |
| plus (new) | `<path d="M12 5v14M5 12h14"/>` | Plus |
| home | `<path d="M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z"/>` | House |
| file | `<path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><path d="M14 3v6h6"/>` | File |
| star | `<path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z"/>` | Star |
| trash | `<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>` | Trash2 |
| cloud | `<path d="M7 18a4 4 0 0 1-.6-8A6 6 0 0 1 18 9a4.5 4.5 0 0 1-.5 9z"/>` | Cloud |
| people | `<circle cx="9" cy="8" r="3"/><path d="M3 20a6 6 0 0 1 12 0M16 11a3 3 0 1 0 0-6M21 20a6 6 0 0 0-4-5.6"/>` | Users |
| settings | `<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>` | Settings |
| import (upload) | `<path d="M12 15V3M7 8l5-5 5 5M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>` | Upload |
| back (chevron left) | `<path d="m15 6-6 6 6 6"/>` | ChevronLeft |
| write (pencil) | `<path d="M4 20h4L19 9l-4-4L4 16z"/>` | Pencil |
| grid (cards) | `<rect x="3" y="4" width="7" height="7" rx="1.5"/><rect x="14" y="4" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>` | LayoutGrid |
| eye (read) | `<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>` | Eye |
| chevron down | `<path d="m6 9 6 6 6-6"/>` | ChevronDown |
| note (comment) | `<path d="M4 4h16v12H8l-4 4z"/>` | MessageSquare |
| clock (snapshot/history) | `<path d="M12 8v4l3 2"/><circle cx="12" cy="12" r="9"/>` | Clock |
| export (download) | `<path d="M12 3v12M7 10l5 5 5-5M4 19h16"/>` | Download |
| more | `<circle cx="5" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>` | Ellipsis |
| close | `<path d="M6 6l12 12M18 6 6 18"/>` | X |
| warning | `<path d="M12 9v4M12 17h.01"/><path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/>` | TriangleAlert |
| check | `<path d="m5 12 5 5 9-10"/>` | Check |

The desktop crate (`ncf::icons`) has a larger set (Search, Plus, Settings, Trash, Link, History, Grid, File, Bold, Palette, Warning, Info, Check, StarFilled, …) drawn the same way; on the web Lucide covers them.
