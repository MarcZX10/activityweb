<script lang="ts">
	import type { Snippet } from 'svelte';

	let { eyebrow, title, children, actions }: { eyebrow: string; title: string; children?: Snippet; actions?: Snippet } = $props();
</script>

<header class="flex flex-wrap items-end justify-between gap-4" data-reveal>
	<div class="flex min-w-0 flex-col gap-2">
		<p class="type-eyebrow">{eyebrow}</p>
		<h1 class="type-title m-0 break-words">{title}</h1>
		{#if children}<div class="max-w-[68ch] text-text-2">{@render children()}</div>{/if}
	</div>
	{#if actions}<div class="flex flex-wrap items-center gap-2">{@render actions()}</div>{/if}
</header>
