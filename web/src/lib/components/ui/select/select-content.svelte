<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 6, children, ...restProps }: SelectPrimitive.ContentProps = $props();
</script>

<SelectPrimitive.Portal>
	<SelectPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="select-content"
		class={cn(
			'z-50 max-h-[min(360px,var(--bits-select-content-available-height))] min-w-[var(--bits-select-anchor-width)] overflow-y-auto rounded-md border border-line-strong bg-menu-bg p-1.5 shadow-ncf-float data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200',
			className
		)}
		{...restProps}
	>
		<SelectPrimitive.Viewport class="flex flex-col gap-0.5">
			{@render children?.()}
		</SelectPrimitive.Viewport>
	</SelectPrimitive.Content>
</SelectPrimitive.Portal>
