<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.TriggerProps = $props();
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'inline-flex h-8 shrink-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-[9px] px-3.5 text-[13px] font-semibold text-text-2 transition-colors duration-150 hover:text-text disabled:opacity-45 data-[state=active]:bg-seg-on data-[state=active]:text-text data-[state=active]:shadow-[0_0_0_1px_var(--line-strong)] [&_svg]:size-4',
		className
	)}
	{...restProps}
/>
