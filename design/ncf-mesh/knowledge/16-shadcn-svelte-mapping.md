---
id: shadcn
title: shadcn-svelte components restyled to ncf-mesh
tags: [shadcn, shadcn-svelte, components, button, tabs, dialog, dropdown-menu, input, switch, badge, card, tooltip, sonner, command, sidebar, table, chart, tailwind-variants]
related: [web-kit, components-actions, components-inputs, components-display, components-overlays]
sources: [web/tailwind.css, source/docs/reference/MESH-DESIGN-BRIEF.md#7, source/docs/reference/mesh-concept.html]
---

# shadcn-svelte components restyled to ncf-mesh

shadcn-svelte copies component source into `src/lib/components/ui/`, so we own it. With `web/tailwind.css` loaded most components are already close (colours, radii and shadows are re-pointed). The edits below bring sizes and states to the Mesh spec. Change the component files once; never restyle per page (NCF: "do not restyle `.btn`, `.panel` or `.tabs` per page").

## Button (`ui/button/button.svelte`, `buttonVariants`)

```ts
export const buttonVariants = tv({
  base: "inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-sm border border-transparent font-semibold leading-none transition-[background-color,border-color,color,box-shadow,transform] duration-150 ease-ncf-out active:translate-y-px disabled:pointer-events-none disabled:opacity-45 disabled:active:translate-y-0 aria-busy:cursor-progress focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg]:fill-none [&_svg]:stroke-[1.8]",
  variants: {
    variant: {
      default: "bg-signal text-ink shadow-ncf-btn hover:bg-signal-deep",
      secondary: "bg-panel border-line-strong text-text hover:bg-hover",
      outline: "bg-panel border-line-strong text-text hover:bg-hover",
      ghost: "text-text-2 hover:bg-hover hover:text-text",
      destructive: "bg-danger text-on-danger hover:brightness-90",
      link: "h-auto px-0 text-signal-hi underline-offset-4 hover:underline",
    },
    size: {
      sm: "h-8 px-3 text-[13px] [&_svg]:size-4",
      default: "h-[38px] px-4 text-[14px] [&_svg]:size-[18px]",
      lg: "h-[46px] px-[22px] text-[15px] [&_svg]:size-[18px]",
      icon: "size-[38px] p-0 text-text-2 hover:text-text [&_svg]:size-[18px]",
      "icon-sm": "size-8 p-0 text-text-2 hover:text-text [&_svg]:size-4",
    },
  },
  defaultVariants: { variant: "default", size: "default" },
});
```

Rules: one `default` (primary) per screen; `destructive` only inside a confirmation; every `icon` button wrapped in a Tooltip and given `aria-label`. Busy: render `<span class="spin"></span>` + "Syncing…" and set `aria-busy="true"` + `disabled`.

## Tabs as the segmented control (`ui/tabs`)

- `TabsList`: `inline-flex h-auto gap-0.5 rounded-md border border-line bg-sunken p-[3px]` (full width: add `flex w-full` and give triggers `flex-1`).
- `TabsTrigger`: `inline-flex h-8 items-center gap-1.5 rounded-[9px] px-3.5 text-[13px] font-semibold text-text-2 transition-colors duration-150 hover:text-text data-[state=active]:bg-seg-on data-[state=active]:text-text data-[state=active]:shadow-[0_0_0_1px_var(--line-strong)]`. Small: `h-7 px-[11px]`.
- Count badge inside a trigger: `rounded-pill bg-signal px-1.5 py-[3px] text-[11px] font-bold leading-none text-ink`.

## Dropdown menu / context menu / select content

- Content: `min-w-[230px] rounded-md border border-line-strong bg-menu-bg p-1.5 shadow-ncf-float flex flex-col gap-0.5`, `sideOffset={6}`.
- Item: `h-[34px] rounded-xs px-2.5 text-[13px] font-medium text-text gap-4 justify-between data-[highlighted]:bg-hover`; selected/checked: `bg-signal-soft text-signal-hi`; destructive variant: `text-danger-hi`; shortcut: render a `<kbd>`.
- Separator: `mx-1.5 my-1 h-px bg-line`.
- Trigger for "Sort **Newest** ⌄": a `secondary` `sm` Button with `<span class="text-text-3 font-medium">Sort</span><b>Newest</b><ChevronDown/>`.

## Input / Textarea / Select trigger

`h-[38px] rounded-sm border border-control-line bg-field px-3 text-[14px] font-medium text-text placeholder:text-text-3 focus-visible:border-signal focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-signal-soft aria-invalid:border-danger aria-invalid:ring-danger-soft`. Label: `text-[13px] font-semibold text-text-2` with `gap-1.5` above the input. Error text: `text-[12px] text-danger-hi`.

## Switch

Root: `h-[26px] w-11 rounded-pill bg-switch-off data-[state=checked]:bg-signal transition-colors duration-150 p-[3px]`. Thumb: `size-5 rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,.25)] data-[state=checked]:bg-ink data-[state=checked]:translate-x-[18px] transition-transform duration-150`.

## Badge → chip and tag

Replace shadcn's Badge variants:
- `chip` (neutral): `h-6 rounded-pill border border-line bg-transparent px-[9px] text-[12px] font-semibold text-text-2`.
- `info`: `h-6 rounded-pill bg-info-soft px-[9px] text-[12px] font-semibold text-info-text`.
- `tag-1/2/3`: `h-5 rounded-[6px] px-[7px] text-[11px] font-semibold bg-tag-soft-N text-tag-text-N`; `tag` (none): `bg-sunken text-text-2`.
No dot variant. Only on data a person can act on (chips) or assigned categories (tags).

## Card → tile

`Card`: `flex flex-col gap-2.5 rounded-lg border border-line bg-panel p-[22px] text-text` with **no** shadow. Remove `CardHeader`'s default padding; title = `.type-heading` (or `.type-tile-title`), description = `text-text-2`. Clickable: render as `<a>` with `hover:border-line-strong transition-colors`.

## Dialog / Alert dialog

- Overlay: `bg-scrim` (no `backdrop-blur`).
- Content: `w-[min(680px,calc(100vw-32px))] rounded-xl border border-line-strong bg-menu-bg p-0 shadow-ncf-lift gap-0`; small: `w-[min(420px,calc(100vw-32px))]`.
- Header: `flex items-center justify-between border-b border-line px-[18px] py-4`; title `.type-dialog`. Body `p-5`. Footer `flex justify-end gap-2.5 border-t border-line px-[18px] py-3.5`, primary last.
- Alert dialog (confirmation): small, the 44px `rounded-[14px] bg-danger-soft text-danger-hi` icon chip, question title (19px heading cut), one sentence, `ghost` Cancel + `destructive` named action. Don't auto-focus the destructive button; Enter must not confirm it.
- Animations: fade 150 ms; confirmation zoom 97%→100% 200 ms (`tw-animate-css`: `data-[state=open]:zoom-in-[0.97] duration-200`). Remove any `zoom-in-95` slide/bounce defaults.

## Tooltip

Content: `rounded-xs bg-tooltip px-[9px] py-[7px] text-[12px] font-medium leading-none text-tooltip-text`, `sideOffset={8}`, no arrow. Text "Name · Shortcut".

## Sonner (toasts)

`<Toaster position="bottom-right" offset={20} gap={8} />` with toast classes `rounded-md bg-toast-bg text-toast-text shadow-ncf-float font-medium py-2 pr-2 pl-3.5 gap-2.5 border-0`; success icon colour `text-toast-ok`; action button = ghost with `text-inherit opacity-80`. No rich colours (`richColors` off). Enter 200 ms rise 8px, exit 300 ms drop 6px.

## Command (palette)

Inside a Dialog placed `top-[18%] translate-y-0` and 620 wide. Input row `px-4 py-3.5 border-b border-line text-[16px] font-medium`, list `p-2 max-h-[330px]`, items `h-[42px] rounded-xs px-3 gap-3 text-[14px] font-medium data-[selected=true]:bg-signal-soft`, group as a 70px `text-[12px] text-text-3` column, footer `px-4 py-2.5 border-t border-line text-[12px] text-text-3` with key hints. Bind Ctrl/Cmd+K.

## Sidebar

Use the shadcn-svelte Sidebar with the variables already mapped (`--sidebar` = side-bg, accent = nav-on). Width `--sidebar-width: 232px`. Menu buttons `h-[38px] rounded-xs px-2.5 gap-2.5 text-[14px] font-medium text-text-2 hover:bg-hover hover:text-text data-[active=true]:bg-nav-on data-[active=true]:text-nav-on-text data-[active=true]:shadow-[inset_0_0_0_1px_var(--line)]`. Group label `.type-group` with `mx-2.5 mt-3 mb-1`. Footer: border-top `line`, Settings link, account row.

## Table (repo lists)

Header row `text-[12px] font-semibold text-text-3` (sentence case, not upper), cells `py-2.5 text-[14px]`, row border `border-line`, row hover `bg-hover`, numbers right-aligned with tabular figures, selected row `bg-nav-on shadow-[inset_0_0_0_1px_var(--line)]`. No zebra stripes, no coloured cells.

## Progress

Use `.mesh-bar` (`<div class="mesh-bar" role="progressbar" aria-valuenow={v}><span style:width="{v}%"></span></div>`) instead of shadcn's Progress, or restyle its indicator with the same gradient class.

## Charts (LayerChart via shadcn-svelte `chart`)

Not part of NCF. Interpretation consistent with the rules: chart marks may use `--chart-1..5` (mapped to the mesh hues blue, violet, pink, coral, then ok-green), because data series are not controls. Axes, grid and labels stay monochrome (`line`, `text-3`, 12px). No gradient areas except the `.mesh-bar` progress look; no glow; no animated drawing longer than 300 ms. Always label series in words next to the chart. See `knowledge/18-applying-to-activity.md`.

## Skeleton, Avatar, Separator, Scroll area

- Skeleton: avoid shimmer (it is looping motion). If needed, a static `bg-sunken rounded-xs` block; prefer words "Loading…".
- Avatar: `size-[30px] rounded-full text-[11px] font-bold text-white bg-avatar-N`.
- Separator: `bg-line`.
- Scroll area thumb: `bg-line-strong`.
