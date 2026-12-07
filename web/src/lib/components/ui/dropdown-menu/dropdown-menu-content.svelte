<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 6, ...restProps }: DropdownMenuPrimitive.ContentProps = $props();
</script>

<DropdownMenuPrimitive.Portal>
	<DropdownMenuPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="dropdown-menu-content"
		class={cn(
			'z-50 flex min-w-[230px] flex-col gap-0.5 rounded-md border border-line-strong bg-menu-bg p-1.5 shadow-ncf-float outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200',
			className
		)}
		{...restProps}
	/>
</DropdownMenuPrimitive.Portal>
