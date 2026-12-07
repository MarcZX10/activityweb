<script lang="ts">
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import type { Snippet } from 'svelte';

	// Wraps any trigger in an NCF tooltip ("Name · Shortcut").
	let { text, children, side = 'top' }: { text: string; children: Snippet<[Record<string, unknown>]>; side?: 'top' | 'bottom' | 'left' | 'right' } = $props();
</script>

<Tooltip.Root>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			{@render children(props)}
		{/snippet}
	</Tooltip.Trigger>
	<Tooltip.Content {side}>{text}</Tooltip.Content>
</Tooltip.Root>
