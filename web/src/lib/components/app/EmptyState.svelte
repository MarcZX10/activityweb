<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, body, icon, action }: { title: string; body: string; icon?: Snippet; action?: Snippet } = $props();
</script>

<div class="mesh-empty grain">
	{#if icon}<div class="mesh-empty-icon">{@render icon()}</div>{/if}
	<p class="type-heading m-0">{title}</p>
	<p class="m-0 max-w-[46ch] text-[13px] text-text-2">{body}</p>
	{#if action}<div class="mt-2">{@render action()}</div>{/if}
</div>
