<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), value = $bindable(''), class: className, ...restProps }: CommandPrimitive.InputProps = $props();
</script>

<div class="flex items-center gap-3 border-b border-line px-4 py-3.5" data-slot="command-input-wrapper">
	<SearchIcon class="size-[18px] shrink-0 text-text-3" strokeWidth={1.8} />
	<CommandPrimitive.Input
		bind:ref
		bind:value
		data-slot="command-input"
		class={cn('w-full bg-transparent text-[16px] font-medium text-text outline-none placeholder:text-text-3 focus-visible:outline-none', className)}
		{...restProps}
	/>
</div>
