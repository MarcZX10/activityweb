<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLAttributes<HTMLDivElement>> = $props();
</script>

<div bind:this={ref} data-slot="dialog-footer" class={cn('flex justify-end gap-2.5 border-t border-line px-[18px] py-3.5', className)} {...restProps}>
	{@render children?.()}
</div>
