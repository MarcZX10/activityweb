<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, heading, children, ...restProps }: CommandPrimitive.GroupProps & { heading?: string } = $props();
</script>

<CommandPrimitive.Group bind:ref data-slot="command-group" class={cn('flex flex-col gap-0.5 py-1', className)} {...restProps}>
	{#if heading}
		<CommandPrimitive.GroupHeading class="px-3 pb-1 pt-2 text-[12px] font-medium text-text-3">{heading}</CommandPrimitive.GroupHeading>
	{/if}
	<CommandPrimitive.GroupItems>
		{@render children?.()}
	</CommandPrimitive.GroupItems>
</CommandPrimitive.Group>
