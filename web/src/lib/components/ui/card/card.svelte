<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	// Card = NCF tile: panel fill, hairline, radius 18, padding 22, never a shadow (R-003, R-041).
	let {
		ref = $bindable(null),
		href,
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLElement>> & { href?: string } = $props();
</script>

<svelte:element
	this={href ? 'a' : 'section'}
	bind:this={ref}
	{href}
	data-slot="card"
	class={cn(
		'flex min-w-0 flex-col gap-2.5 rounded-lg border border-line bg-panel p-[22px] text-text',
		href && 'transition-colors duration-150 hover:border-line-strong',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</svelte:element>
