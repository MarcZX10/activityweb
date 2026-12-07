<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: DropdownMenuPrimitive.ItemProps = $props();
</script>

<DropdownMenuPrimitive.Item
	bind:ref
	data-slot="dropdown-menu-item"
	class={cn(
		'flex h-[34px] cursor-default select-none items-center justify-between gap-4 rounded-xs px-2.5 text-[13px] font-medium text-text outline-none data-[highlighted]:bg-hover data-[disabled]:opacity-45 [&_svg]:size-4',
		className
	)}
	{...restProps}
/>
