<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { ago, osLabel, vendorLabel, buildIcons, buildLinks } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import ScoreBar from './ScoreBar.svelte';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import CodeIcon from '@lucide/svelte/icons/code';
	import UsersIcon from '@lucide/svelte/icons/users';
	import InfoIcon from '@lucide/svelte/icons/info';
	import ScaleIcon from '@lucide/svelte/icons/scale';

	let { build, showRank = true, actions = false }: { build: BuildSummary; showRank?: boolean; actions?: boolean } = $props();
	const s = $derived(build.score?.value ?? null);
	const links = $derived(actions ? buildLinks(build) : []);
	const icon = { download: DownloadIcon, source: CodeIcon, community: UsersIcon };
	const base =
		'relative z-10 h-7 items-center gap-1.5 rounded-sm border border-line-strong bg-panel px-2.5 text-[12px] font-semibold text-text transition-colors duration-150 hover:bg-hover [&_svg]:size-3.5';
	const btn = `${base} inline-flex`;
	// The whole row already opens the build, so Details and Compare only show where there's room.
	const wide = `${base} hidden phone:inline-flex`;
</script>

<div
	data-reveal
	class="group relative grid grid-cols-[auto_auto_minmax(0,1fr)_auto] items-center gap-3 rounded-md p-2.5 transition-colors duration-150 hover:bg-hover phone:grid-cols-[auto_auto_minmax(0,1fr)_200px]"
>
	<a href="/builds/{build.id}" class="absolute inset-0 rounded-md" aria-label="{build.name} details"></a>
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
		{#if actions}
			<span class="mt-1.5 flex flex-wrap gap-1.5">
				{#each links as l (l.href + l.label)}
					{@const Icon = icon[l.kind]}
					<a href={l.href} target="_blank" rel="noopener noreferrer" class={btn}><Icon aria-hidden="true" />{l.label}</a>
				{/each}
				<a href="/builds/{build.id}" class={wide}><InfoIcon aria-hidden="true" />Details</a>
				<a href="/compare?a={encodeURIComponent(build.id)}" class={wide}><ScaleIcon aria-hidden="true" />Compare</a>
			</span>
		{/if}
	</span>
	<span class="flex flex-col items-end gap-1.5 self-start pt-1 phone:items-stretch">
		<span class="flex items-baseline justify-end gap-1.5">
			<span class="type-heading text-[20px] tabular-nums">{s ?? '–'}</span>
			{#if build.scoreDelta}
				<span class="text-[12px] text-text-3" title="{build.scoreDelta > 0 ? 'Up' : 'Down'} {Math.abs(build.scoreDelta)} since the last change">{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
			{/if}
		</span>
		<ScoreBar value={s} label="actiVIty score for {build.name}" class="hidden phone:block" />
	</span>
</div>
