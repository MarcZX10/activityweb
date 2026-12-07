---
id: activity
title: Applying ncf-mesh to actiVIty (interpretation)
tags: [activity, application, dashboard, repo, stats, charts, honesty, layout, interpretation]
related: [shell, components-display, shadcn, writing, mesh, accessibility]
sources: [RULES.md, knowledge/07-shell-and-layout.md, knowledge/10-components-display.md]
---

# Applying ncf-mesh to actiVIty (interpretation)

This page is **not** from NCF. It is how the NCF rules map onto a GitHub repo statistics site (the Buildwatch rebuild). Where it conflicts with anything in `RULES.md` or `source/`, those win. The real data model comes from the websiteport research thread, not from here.

## Screen map using NCF recipes

- **Home**: the home grid rhythm. Hero (mesh) with eyebrow = date or "actiVIty / N repos", greeting-sized title (e.g. "Repo activity"), one line of real summary ("12 repos changed this week."), primary button (e.g. "Add repo") and a secondary ("Open on GitHub"). Row 2: a focus tile (the most recently active repo: cover, name, last commit line, mesh progress for something real like release progress, "Open repo →") plus two stat tiles with real big numbers ("Commits this week", "Open issues"). Row 3: the repo list (3 columns) and a side tile (e.g. "Recent releases").
- **Repo list**: rows with a mesh cover (`coverClass(repo.fullName)`, initial = first letter), bold name + caption ("TypeScript · 214 commits · pushed 2h ago"), trailing chip only if actionable (branch, a version a person can open). Or a table (shadcn Table restyled) when comparing many numbers.
- **Repo detail**: page header (eyebrow "Repos / owner", giant title = repo name, fitted), a segmented control for views (Overview · Commits · Releases · Issues), toolbar actions on the right. Inspector (≥1080) for metadata facts (`<dl>`), hidden below 1080.
- **Command palette**: jump to any repo, "Add repo", "Switch to dark", "Open settings".
- **Status bar** (optional on web): "**42** repos · **3** archived · Synced 2 minutes ago".

## Honest stats (the owner asked for more honesty)

NCF already forbids made-up metrics (R-074). For a stats site that means:
- Every number shows where it came from and when: caption "From the GitHub API · 4 minutes ago".
- Derived scores (anything like "stability %" or "graphics %") must say how they are computed, in a tooltip or a "How this is measured" line, and show "Not measured" rather than a guess or a default.
- No status dots for health. Say it: "Build passing on main · 3h ago", "No commits in 90 days".
- Don't colour numbers green/red for good/bad. If a result needs a tone, use words plus at most the `ok-text` / `danger-hi` text colour on the word, never a fill or dot.
- Counts written plainly: "1,240", "3 releases"; never padded; tabular figures.

## Charts

- Sparingly: a commit-activity bar or line per repo is fine. Use `--chart-1..5` for marks only; axes, ticks, gridlines in `line` / `text-3`; tooltips styled like NCF tooltips (inverted).
- No gradient area fills, glows, 3D, or animated draw-ins over 300 ms. A single series in `--chart-1` (mesh blue) or in `--signal` ink both fit; ink is the more "monochrome controls" reading.
- A contribution heatmap would need a colour ramp; NCF has none. Build it from `--signal` at stepped opacities (monochrome), not a green ramp.
- Always pair a chart with the number in words.

## Motion budget for a data site

- No number count-up loops; at most one ≤600 ms page-load reveal.
- Live refresh: swap values without animation, update "Synced … ago" text. No pulsing.
