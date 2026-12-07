<script lang="ts" module>
	import { type VariantProps, tv } from 'tailwind-variants';

	// Badge replaced by NCF chips (actionable data) and tags (categories). No dot variant (R-070).
	export const badgeVariants = tv({
		base: 'inline-flex shrink-0 items-center gap-1 whitespace-nowrap font-semibold leading-none [&_svg]:size-3.5 [&_svg]:shrink-0',
		variants: {
			variant: {
				chip: 'h-6 rounded-pill border border-line bg-transparent px-[9px] text-[12px] text-text-2',
				info: 'h-6 rounded-pill bg-info-soft px-[9px] text-[12px] text-info-text',
				tag: 'h-5 rounded-[6px] bg-sunken px-[7px] text-[11px] text-text-2',
				'tag-1': 'h-5 rounded-[6px] bg-tag-soft-1 px-[7px] text-[11px] text-tag-text-1',
				'tag-2': 'h-5 rounded-[6px] bg-tag-soft-2 px-[7px] text-[11px] text-tag-text-2',
				'tag-3': 'h-5 rounded-[6px] bg-tag-soft-3 px-[7px] text-[11px] text-tag-text-3'
			}
		},
		defaultVariants: { variant: 'tag' }
	});
	export type BadgeVariant = VariantProps<typeof badgeVariants>['variant'];
</script>

<script lang="ts">
	import type { HTMLAnchorAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let {
		ref = $bindable(null),
		href,
		class: className,
		variant = 'tag',
		children,
		...restProps
	}: WithElementRef<HTMLAnchorAttributes> & { variant?: BadgeVariant } = $props();
</script>

<svelte:element
	this={href ? 'a' : 'span'}
	bind:this={ref}
	data-slot="badge"
	{href}
	class={cn(badgeVariants({ variant }), href && 'transition-colors hover:border-line-strong hover:text-text', className)}
	{...restProps}
>
	{@render children?.()}
</svelte:element>
