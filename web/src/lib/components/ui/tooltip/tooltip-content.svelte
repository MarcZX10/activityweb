<script lang="ts">
	import { Tooltip as TooltipPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 8, children, ...restProps }: TooltipPrimitive.ContentProps = $props();
</script>

<TooltipPrimitive.Portal>
	<TooltipPrimitive.Content
		bind:ref
		data-slot="tooltip-content"
		{sideOffset}
		class={cn(
			'z-50 max-w-[280px] rounded-xs bg-tooltip px-[9px] py-[7px] text-[12px] font-medium leading-snug text-tooltip-text animate-in fade-in-0 duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
	</TooltipPrimitive.Content>
</TooltipPrimitive.Portal>
