<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: CommandPrimitive.ItemProps = $props();
</script>

<CommandPrimitive.Item
	bind:ref
	data-slot="command-item"
	class={cn(
		'flex h-[42px] cursor-default select-none items-center gap-3 rounded-xs px-3 text-[14px] font-medium text-text outline-none data-[disabled]:opacity-45 data-[selected]:bg-signal-soft [&_svg]:size-[18px] [&_svg]:shrink-0 [&_svg]:text-text-2',
		className
	)}
	{...restProps}
/>
