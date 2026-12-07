<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import CheckIcon from '@lucide/svelte/icons/check';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children: childrenProp, ...restProps }: DropdownMenuPrimitive.RadioItemProps = $props();
</script>

<DropdownMenuPrimitive.RadioItem
	bind:ref
	data-slot="dropdown-menu-radio-item"
	class={cn(
		'flex h-[34px] cursor-default select-none items-center justify-between gap-4 rounded-xs px-2.5 text-[13px] font-medium text-text outline-none data-[highlighted]:bg-hover data-[state=checked]:bg-signal-soft data-[state=checked]:text-signal-hi',
		className
	)}
	{...restProps}
>
	{#snippet children({ checked })}
		<span>{@render childrenProp?.({ checked })}</span>
		{#if checked}<CheckIcon class="size-4" strokeWidth={1.8} />{/if}
	{/snippet}
</DropdownMenuPrimitive.RadioItem>
