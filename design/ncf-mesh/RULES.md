# ncf-mesh rules: the contract for actiVIty

Every rule here comes from NativeCompute/NCF on the `ncf-mesh` branch (commit `262e7cc`, tag line `v0.5.1-mesh.1`), mainly `AGENTS.md`, `docs/design-language.md` and `docs/reference/MESH-DESIGN-BRIEF.md`. Each rule has an id so code reviews and the knowledge index can point at it. Where a rule had to be translated from the desktop crate to the web, the rule says so and the translation is marked **(web)**.

Order of truth when two sources disagree: `source/ncf.toml` (the tokens) > `source/docs/reference/MESH-DESIGN-BRIEF.md` + `mesh-concept.html` > the other docs. The CHANGELOG lists the few concept values that were moved to pass contrast; the tokens already carry the moved values.

## Look: the five rules

- **R-001 Monochrome controls.** The primary action is ink: `#09090B` with `#FAFAFA` text in light, `#FAFAFA` with `#09090B` text in dark. Nothing interactive is coloured except danger (red) and the focus ring (violet).
- **R-002 Colour is light, not paint.** Colour comes only from the mesh: soft radial blobs of coral, violet, blue and pink over a deep base, with fine grain. Allowed places: the hero, covers, the app mark, empty states, progress bars, the selected-row marker. If anything else wants colour, the answer is no.
- **R-003 Hairlines, not shadows.** Surfaces are flat (`panel` white in light, graphite `#111113` in dark) with a 1px `line` border. Tiles, cards and rows have **no shadow**. Only things that float get one: menus, popovers, toasts, dialogs, the command palette.
- **R-004 Wide, bold type.** Mona Sans everywhere. Titles, headings and big numbers use the wide cuts (112% display, 108% heading) at 700 with tight tracking; UI and body text use normal width.
- **R-005 Quiet motion.** 100 to 200 ms, ease-out, nothing bounces. Buttons nudge down 1px when pressed. `prefers-reduced-motion` turns it all off.

## Tokens only

- **R-010** Every colour is a `var(--…)` from `web/ncf-tokens.css` (or a Tailwind utility mapped to one in `web/tailwind.css`). Never a hex, `rgb()` or Tailwind palette colour (`bg-zinc-900`, `text-violet-500`) in app code. Exception: the fixed hero values (`#FAFAFA` text and the hero button fills) that live in `web/mesh.css`.
- **R-011** Every size comes from the scales: spacing `--s-*` (4/8 grid) and `--l-*` layout tokens, radii `--r-*`, type `--type-*`. Tailwind spacing utilities are fine because they sit on the 4px grid (`p-[22px]` style arbitrary values are allowed only when the value is an NCF token, such as tile padding 22).
- **R-012** Every shadow is one of `--shadow-rest`, `--shadow-float`, `--shadow` (lift), `--shadow-win`, `--shadow-btn`, `--shadow-seg`, `--shadow-page` (utilities `shadow-ncf-*`).
- **R-013** Every duration comes from `--m-*` (100, 150, 200, 300; press 100; toast in 200 / out 300; spin 800; blink 1100) and every curve from `--ease-out` `cubic-bezier(0.16, 1, 0.3, 1)` or `--ease-in` `cubic-bezier(0.7, 0, 0.84, 0)`.
- **R-014** A value missing from the tokens is added to the tokens file first, never inlined in a component.

## Colour use

- **R-020** One accent, and it is ink: `signal`. It fills the primary button, the switch when on, the caret and the focused field border. Text on it is `ink`.
- **R-021** Selection is a soft fill (`nav-on` + `nav-on-text`, `seg-on`, `signal-soft`), never an inversion.
- **R-022** Danger (`danger`, `danger-hi`, `danger-soft`) only for destructive actions and errors. `ok` / `warn` only for results and warnings, never decoration.
- **R-023** Tag hues (violet, amber, coral: `tag-soft-N` / `tag-text-N`) only on tags for categories a person assigns. Group colours (`group-N`) only as the small bar or dot of a lane a person colours.
- **R-024** Never special-case one cast. If something looks wrong in light or dark, the token is wrong.
- **R-025** The appearance follows the system by default, with Light and Dark as choices.

## Mesh

- **R-030** Apps never build gradients. Use the mesh classes in `web/mesh.css`: `.mesh-hero`, `.mesh-cover-{0,1,2}`, `.mesh-mark`, `.mesh-empty`, `.mesh-bar`, `.mesh-marker` (plus `.grain`).
- **R-031** The hero is a dark mesh in both casts; its text is always `#FAFAFA` (eyebrow at 75%, body at 86%).
- **R-032** A cover is picked by a stable hash of the item id (`coverFor(id)` in `web/mesh.ts`, FNV-1a mod 3) so an item always keeps its cover.
- **R-033** The mesh never animates: no drifting blobs, no shimmer, no parallax.
- **R-034** No real blur, frosted glass or `backdrop-filter` anywhere, including the hero's secondary button and the modal scrim.

## Shape and depth

- **R-040** Radii from the scale only: 8 nav, menu and palette items; 10 buttons, inputs, selects; 12 segmented control (inner 9), menus, rows, cards, notes, toasts; 18 tiles, lanes, sections, hero; 22 dialogs and palette; pill for chips, switches, progress, avatars; 6 for tags and keycaps; 7 for the mark and the marker; 14 for the 44–46px icon chips.
- **R-041** No shadow under a tile, card, row or section. A clickable tile shows hover with a `line-strong` border, not a lift.
- **R-042** Disabled is the element at 45% opacity, with no press nudge.

## Type

- **R-050** Display cut (wide 112%, 700, tracking −0.035em) only at 24px and up: page titles, the hero greeting, big numbers. Below 24px use the heading cut (108%, 700).
- **R-051** Eyebrows (12px 600, +0.04em) and sidebar group labels (11px 600, +0.06em) are the only capitals. Write them in sentence case and let CSS upper-case them.
- **R-052** Sentence case for buttons, labels, headings and body. Product names keep their own case.
- **R-053** Tabular figures everywhere (`font-variant-numeric: tabular-nums`).
- **R-054** No monospace face in the interface; keycaps are Mona Sans 500 at 11px. No system fallback font as the design font: ship Mona Sans (`web/fonts/mona-sans-vf.woff2`).
- **R-055** Long text in a fixed width is truncated with an ellipsis at render width (CSS `text-overflow: ellipsis`), never by character count.

## Interaction and accessibility

- **R-060** Every interactive element shows a focus ring on keyboard focus: 2px `focus` (violet `#6E56FF` light / `#9D8CFF` dark), offset 2px, following its corners. Pointer presses don't show it (`:focus-visible`).
- **R-061** Every icon-only button has a tooltip with its name and shortcut ("Settings · Ctrl+,") and an `aria-label`.
- **R-062** Hit targets are at least 44px on the web (desktop: 28px). (web) Visual controls may be 38/32 tall; pad the hit area to 44 on touch.
- **R-063** Every text/background pair meets WCAG AA (4.5:1 text, 3:1 control outlines and focus ring). The token set already passes; check your own pairs.
- **R-064** One primary button per screen. Verbs first on buttons.
- **R-065** Esc closes every overlay. Enter never confirms a danger confirmation. Ctrl/Cmd+K opens the command palette.

## Never

- **R-070** Status-dot badges ("● Live", "● Synced", green dots). Say state in words: "Synced 2 minutes ago".
- **R-071** Pills on static text. A chip labels data a person can act on.
- **R-072** Emoji in the interface.
- **R-073** Motion over 300 ms (exceptions: a web page-load reveal up to 600 ms, the spinner loop). Bouncy, elastic, spring or overshooting easing anywhere.
- **R-074** Made-up people, content, metrics or testimonials. Custom cursors. Cartoon illustration.
- **R-075** Colour on links, controls or selection.
- **R-076** Corners off the radius scale.
- **R-077** Any gradient other than the NCF mesh classes.
- **R-078** Mixing NCF's older web look (`web/ncf.css` v0.5.1: frosted header pill, Bento style) with Mesh in one product. actiVIty uses Mesh only.

## Writing

- **R-080** Direct, plain, calm, specific, short. No exclamation marks, no "Oops", no apologies for normal things.
- **R-081** Notices: title says what happened in 2–4 words; body says the next step.
- **R-082** Errors say what went wrong in plain words, then how to fix it. Never a raw error code alone.
- **R-083** Empty states: a title that states the state, one line on how to change it, one button.
- **R-084** Busy labels end in "…" ("Syncing…"). Destructive buttons name the thing ("Delete repo"), never "OK".
- **R-085** Middle dot `·` between short facts and between an action and its shortcut. Numerals for all numbers, never padded ("3", not "03").
- **R-086** Use: Delete, Settings, Folder, Sign in / Sign out, Could not / Can't, Download it. Not: Remove permanently, Preferences, Directory, Log in, Unable to, Click here.
