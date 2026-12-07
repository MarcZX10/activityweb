<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { ago, osLabel, vendorLabel, buildIcons } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import ScoreBar from './ScoreBar.svelte';

	let { build, showRank = true }: { build: BuildSummary; showRank?: boolean } = $props();
	const s = $derived(build.score?.value ?? null);
</script>

<a
	href="/builds/{build.id}"
	data-reveal
	class="grid grid-cols-[auto_auto_minmax(0,1fr)_auto] items-center gap-3 rounded-md p-2.5 transition-colors duration-150 hover:bg-hover phone:grid-cols-[auto_auto_minmax(0,1fr)_200px]"
>
	{#if showRank}
		<span class="num-badge" aria-label={build.rank ? `Rank ${build.rank}` : 'Not ranked'}>{build.rank ?? '–'}</span>
	{:else}
		<span class="w-0"></span>
	{/if}
	<Cover id={build.id} name={build.name} icons={buildIcons(build)} />
	<span class="flex min-w-0 flex-col gap-0.5">
		<span class="truncate text-[14px] font-semibold text-text">{build.name}</span>
		<span class="truncate text-[12px] text-text-3">
			{build.author} · {vendorLabel(build.vendors)} · {osLabel(build.os)} · {build.status ?? 'Unknown'} · {build.verified ? 'Verified' : 'Estimated'}
		</span>
		<span class="hidden truncate text-[12px] text-text-3 phone:block">
			{#if build.repo?.lastEventAt}Last commit or release {ago(build.repo.lastEventAt)}{:else if build.repo?.kind === 'untracked' || !build.repo}Source activity not trackable{:else}No activity seen yet{/if}
		</span>
	</span>
	<span class="flex flex-col items-end gap-1.5 phone:items-stretch">
		<span class="flex items-baseline justify-end gap-1.5">
			<span class="type-heading text-[20px] tabular-nums">{s ?? '–'}</span>
			{#if build.scoreDelta}
				<span class="text-[12px] text-text-3" title="{build.scoreDelta > 0 ? 'Up' : 'Down'} {Math.abs(build.scoreDelta)} since the last change">{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
			{/if}
		</span>
		<ScoreBar value={s} label="actiVIty score for {build.name}" class="hidden phone:block" />
	</span>
</a>
