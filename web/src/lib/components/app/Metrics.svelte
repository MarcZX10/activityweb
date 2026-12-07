<script lang="ts">
	import { metricParts } from '#lib/format.js';
	// Prose with its key figures picked out: bold and in the brightest text ink.
	let { text }: { text: string | null | undefined } = $props();
	const parts = $derived(metricParts(text));
</script>

{#each parts as p, i (i)}{#if p.metric}<strong class="font-semibold text-text">{p.text}</strong>{:else}{p.text}{/if}{/each}
