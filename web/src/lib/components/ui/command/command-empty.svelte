<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: CommandPrimitive.EmptyProps = $props();
</script>

<CommandPrimitive.Empty bind:ref data-slot="command-empty" class={cn('px-3 py-6 text-center text-[13px] text-text-3', className)} {...restProps} />
