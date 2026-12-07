---
id: writing
title: Writing in the interface
tags: [writing, voice, copy, microcopy, errors, empty-state, notices, buttons, case, numbers]
related: [typography, components-overlays, components-inputs, rules]
sources: [source/docs/writing.md, source/docs/reference/MESH-DESIGN-BRIEF.md#9]
---

# Writing in the interface

NativeCompute talks like a capable colleague: direct, plain and calm. It says what happened, then what to do next, and stops. Applies to every word: buttons, labels, notices, empty states, errors, settings, docs.

## Voice

- **Direct.** "Delete this repo?" not "Are you sure you would like to delete this repo?"
- **Plain.** "Saved", not "Persisted". "Could not open the file", not "File I/O error".
- **Calm.** No exclamation marks. No "Oops", "Uh oh", "Whoops", no apologies for normal things.
- **Specific.** Name the thing: "Snapshot restored", not "Done".
- **Short.** One idea per sentence, one or two sentences per notice.
- **Human.** "You" and "your". The app does not say "I" or "we" (a website may speak as a studio).

## Case

Sentence case for buttons, labels, menu items, settings, notices, headings. Upper case only for eyebrows (and sidebar group labels), applied by CSS. Product names keep their case: GitHub, NativeCompute.

## Buttons and menu items

- Start with a verb: **Add repo**, **Export**, **Open on GitHub**, **Download it**.
- Name the result, not the mechanism: **Save a copy**, not **Duplicate file**.
- Destructive buttons say exactly what they destroy: **Delete**, **Remove from list**, **Discard changes**. Never **OK** or **Yes**. The safe answer is **Cancel** or **Keep it**.
- Busy labels end in "…": **Syncing…**.

## Notices

Title: what happened in 2–4 words. Body: the next step or where to find it.
- Do: **Snapshot taken.** Find it under More → Snapshots. / **Scene moved.** Ctrl+Z puts it back. / **Ledger 0.2.0 is out.** Download it from Settings → About.
- Don't: **Success!** Your snapshot has been successfully created. / **Update available!** Click here to update now!

## Errors and warnings

Say what went wrong in plain words, then how to fix it. Never blame, never a raw code alone. If the system message helps, put it after: "Could not save. *Permission denied (os error 13).*"
- **That is not a web address.** Set the link in Settings. (not "Invalid URL.")
- **Nothing to export.** Choose a page. (not "Export failed: 0 pages selected.")
- **Could not save.** The folder is read-only. Pick another one in Settings. (not "Error 13".)

## Confirmations

Title is the question naming the thing (**Delete this repo?**). Body says what happens and whether it can be undone ("This can't be undone."). The yes button repeats the verb (**Delete**). Only ask before something that loses work.

## Empty states

A title that says the state, one line that says how to change it, the button that does it: "No repos tracked yet" / "Add a GitHub repo and its stats show up here." / [Add repo].

## Fields and hints

Hints say what goes in the field, not "Enter…": **Filter repos**, **owner/name**. Shortcuts after a middle dot: **Search · Ctrl+K**.

## Settings

Label is the setting, hint is the effect: **Compact rows** / *One line per repo.* Switches are named for the on state. Section labels read like places.

## Tooltips

Action name, then shortcut after a middle dot. No full stops: **Settings · Ctrl+,**, **Close · Esc**.

## Labels and readouts

Short facts in sentence case separated by middle dots: **Up to date · 0.4.0**, **42 repos · 3 archived**, **Synced · 2m ago**. Counts as you'd say them (**3 notes**, **Page 2 of 14**), never padded (**03**).

## Numbers, time, symbols

Numerals for all numbers. Arrows for paths through the interface (Settings → About). Middle dot between short facts. Curly apostrophes fine in prose.

## Words we use

| Use | Not |
|---|---|
| Delete | Remove permanently, Erase, Destroy |
| Settings | Preferences, Options, Config |
| Folder | Directory |
| Sign in, Sign out | Log in, Login, Log out |
| Could not, Can't | Unable to, Failed to |
| Download it | Click here |

## State in words, never dots

"Synced to your cloud", "Saved", "Last commit 3 days ago" — never "● Live" or a coloured dot. This is an owner preference repeated across the brief and AGENTS.md.
