<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import CheckIcon from '@lucide/svelte/icons/check';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, value, label, children: childrenProp, ...restProps }: SelectPrimitive.ItemProps = $props();
</script>

<SelectPrimitive.Item
	bind:ref
	{value}
	data-slot="select-item"
	class={cn(
		'flex h-[34px] cursor-default select-none items-center justify-between gap-4 rounded-xs px-2.5 text-[13px] font-medium text-text outline-none data-[highlighted]:bg-hover data-[selected]:bg-signal-soft data-[selected]:text-signal-hi data-[disabled]:opacity-45',
		className
	)}
	{...restProps}
>
	{#snippet children({ selected, highlighted })}
		<span class="truncate">
			{#if childrenProp}{@render childrenProp({ selected, highlighted })}{:else}{label || value}{/if}
		</span>
		{#if selected}<CheckIcon class="size-4" strokeWidth={1.8} />{/if}
	{/snippet}
</SelectPrimitive.Item>
