<script lang="ts">
	import Metrics from './Metrics.svelte';
	import type { Score } from '#lib/api.js';
	import { progressColor, basisLabel } from '#lib/format.js';

	let { score }: { score: Score } = $props();
</script>

<div class="flex flex-col">
	{#each score.parts as p (p.key)}
		<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 gap-y-1.5 border-b border-line py-3 last:border-0">
			<span class="flex items-baseline gap-2">
				<span class="text-[14px] font-semibold">{p.label}</span>
				<span class="text-[12px] text-text-3">{Math.round(p.weight * 100)}% of the score</span>
			</span>
			<span class="text-right text-[14px] font-semibold tabular-nums">{p.value === null ? 'Not measured' : `${Math.round(p.value)}%`}</span>
			<div class="col-span-2 mesh-bar" role="progressbar" aria-label={p.label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={p.value ?? undefined}>
				<span style:width="{p.value ?? 0}%" style:background={progressColor(p.value)}></span>
			</div>
			<span class="col-span-2 text-[12px] text-text-3">{#if p.basis}{`${basisLabel(p.basis)} · `}{/if}<Metrics text={p.note} /></span>
		</div>
	{/each}
</div>
