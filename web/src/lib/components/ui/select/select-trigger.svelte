<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: SelectPrimitive.TriggerProps = $props();
</script>

<SelectPrimitive.Trigger
	bind:ref
	data-slot="select-trigger"
	class={cn(
		'flex h-[38px] w-full items-center justify-between gap-2 rounded-sm border border-control-line bg-field px-3 text-left text-[14px] font-medium text-text outline-none transition-[border-color,box-shadow] duration-150 focus-visible:border-signal focus-visible:ring-[3px] focus-visible:ring-signal-soft data-[placeholder]:text-text-3 disabled:opacity-45 [&>span]:truncate',
		className
	)}
	{...restProps}
>
	{@render children?.()}
	<ChevronDownIcon class="size-4 shrink-0 text-text-3" strokeWidth={1.8} />
</SelectPrimitive.Trigger>
