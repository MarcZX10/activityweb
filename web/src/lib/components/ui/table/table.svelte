<script lang="ts">
	import type { HTMLTableAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLTableAttributes> = $props();
</script>

<div data-slot="table-container" class="relative w-full overflow-x-auto">
	<table
		bind:this={ref}
		data-slot="table"
		class={cn(
			'w-full caption-bottom border-collapse text-[14px] [&_th]:h-10 [&_th]:px-3 [&_th]:text-left [&_th]:align-middle [&_th]:text-[12px] [&_th]:font-semibold [&_th]:text-text-3 [&_td]:px-3 [&_td]:py-2.5 [&_td]:align-middle [&_tr]:border-b [&_tr]:border-line [&_tbody_tr]:transition-colors [&_tbody_tr:hover]:bg-hover [&_tbody_tr:last-child]:border-0 [&_.num]:text-right',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
	</table>
</div>
