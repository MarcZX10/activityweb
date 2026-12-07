<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLAttributes<HTMLHeadingElement>> = $props();
</script>

<h3 bind:this={ref} data-slot="card-title" class={cn('type-heading m-0', className)} {...restProps}>
	{@render children?.()}
</h3>
