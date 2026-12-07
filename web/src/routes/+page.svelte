<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import BuildRow from '#lib/components/app/BuildRow.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import ScoreBar from '#lib/components/app/ScoreBar.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import Cover from '#lib/components/app/Cover.svelte';
	import { reveal, countUp } from '#lib/components/app/motion.js';
	import { ago, date, vendorLabel } from '#lib/format.js';
	import PlugIcon from '@lucide/svelte/icons/plug-zap';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import type { BuildSummary } from '#lib/api.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const o = $derived(data.overview);

	let tab = $state('all');
	const lists = $derived.by(() => {
		const b: BuildSummary[] = o?.builds ?? [];
		return {
			all: b,
			nvidia: b.filter((x) => x.vendors.includes('nvidia')),
			amd: b.filter((x) => x.vendors.includes('amd')),
			lowend: b.filter((x) => x.lowEnd).sort((a, z) => (a.lowEnd!.rank ?? 99) - (z.lowEnd!.rank ?? 99))
		};
	});
	const focus = $derived.by(() => {
		const b: BuildSummary[] = o?.builds ?? [];
		// The focus tile is the most recently active build with a tracked repo, else the top build.
		return [...b].filter((x) => x.repo?.lastEventAt).sort((a, z) => (z.repo!.lastEventAt! > a.repo!.lastEventAt! ? 1 : -1))[0] ?? b[0];
	});
	const today = new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' });
</script>

<svelte:head><title>actiVIty · GTA VI PC build tracker</title></svelte:head>

{#if !o}
	<div class="mx-auto max-w-[640px] p-4 phone:p-7">
		<EmptyState title="Could not reach the server" body={data.overviewError ?? 'Reload the page to try again.'}>
			{#snippet icon()}<PlugIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
			{#snippet action()}<Button onclick={() => location.reload()}>Reload</Button>{/snippet}
		</EmptyState>
	</div>
{:else}
	<div use:reveal class="grid max-w-[1180px] grid-cols-1 gap-[18px] p-4 phone:p-7 inspector:grid-cols-4 [grid-template-areas:'hero''cont''stat''stat2''list''side'] inspector:[grid-template-areas:'hero_hero_hero_hero''cont_cont_stat_stat2''list_list_list_side']">
		<!-- Hero: the only mesh on the page (R-002) -->
		<section class="mesh-hero [grid-area:hero]" data-reveal>
			<p class="type-eyebrow hero-eyebrow">{today} · actiVIty / {o.counts.builds} builds</p>
			<h1 class="type-hero m-0 max-w-[18ch]">Which GTA VI PC builds actually run</h1>
			<p class="hero-body max-w-[60ch]">
				{o.counts.builds} community builds, scored from published weights. {o.counts.highConfidence} have a full benchmark log behind
				their score, {o.counts.estimated} {o.counts.estimated === 1 ? 'is' : 'are'} estimated, and {o.counts.reposActiveLast7d}
				{o.counts.reposActiveLast7d === 1 ? 'repo' : 'repos'} changed this week.
			</p>
			<div class="mt-2 flex flex-wrap gap-2.5">
				<a href="/builds" class="inline-flex h-[38px] items-center rounded-sm px-4 text-[14px] font-semibold hero-primary transition-opacity duration-150 hover:opacity-90 active:translate-y-px">See every build</a>
				<a href="/method" class="inline-flex h-[38px] items-center rounded-sm px-4 text-[14px] font-semibold hero-secondary transition-colors duration-150 hover:bg-white/20 active:translate-y-px">How scoring works</a>
			</div>
		</section>

		<!-- Focus tile -->
		{#if focus}
			<Card.Root href="/builds/{focus.id}" class="[grid-area:cont]" data-reveal>
				<p class="type-eyebrow">{focus.repo?.lastEventAt ? 'Most recently active' : 'Top build'}</p>
				<div class="flex items-center gap-3">
					<Cover id={focus.id} name={focus.name} />
					<div class="min-w-0">
						<p class="type-tile-title m-0 truncate">{focus.name}</p>
						<p class="m-0 truncate text-[13px] text-text-2">
							{focus.author} · {vendorLabel(focus.vendors)} ·
							{focus.repo?.lastEventAt ? `last change ${ago(focus.repo.lastEventAt)}` : `updated ${date(focus.updatedAt)}`}
						</p>
					</div>
				</div>
				<p class="m-0 line-clamp-2 text-text-2">{focus.summary}</p>
				<div class="flex items-center gap-3">
					<ScoreBar value={focus.score?.value ?? null} label="actiVIty score" class="flex-1" />
					<span class="text-[14px] font-semibold tabular-nums">{focus.score?.value ?? '–'}</span>
				</div>
				<span class="mt-auto font-semibold text-signal-hi">Open build →</span>
			</Card.Root>
		{/if}

		<!-- Stat tiles: the best verified score per vendor, replacing BuildWatch's readiness bars -->
		{#each [['nvidia', 'stat'], ['amd', 'stat2']] as [v, area] (v)}
			{@const best = o.bestVerified[v as 'nvidia' | 'amd']}
			<Card.Root href={best ? `/builds/${best.id}` : undefined} class="[grid-area:{area}]" data-reveal>
				<p class="type-eyebrow">Best verified · {v === 'nvidia' ? 'NVIDIA' : 'AMD'}</p>
				<p class="type-number m-0 mt-1" use:countUp={best?.score ?? null}>{best?.score ?? '–'}</p>
				<p class="m-0 text-text-2">{best ? `${best.name}, out of 100` : 'No verified build yet'}</p>
				<ScoreBar value={best?.score ?? null} label="Best verified {v === 'nvidia' ? 'NVIDIA' : 'AMD'} score" class="mt-auto" />
				<p class="m-0 text-[12px] text-text-3">The highest actiVIty score among tester-verified builds for this vendor. Estimated builds never move it.</p>
			</Card.Root>
		{/each}

		<!-- The list -->
		<Card.Root class="[grid-area:list]" data-reveal>
			<Card.Header>
				<Card.Title>The race</Card.Title>
				<Button href="/builds" variant="ghost" size="sm">View all</Button>
			</Card.Header>
			<Tabs.Root bind:value={tab} class="gap-3">
				<Tabs.List>
					<Tabs.Trigger value="all">All <span class="text-text-3">{lists.all.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="nvidia">NVIDIA <span class="text-text-3">{lists.nvidia.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="amd">AMD <span class="text-text-3">{lists.amd.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="lowend">Low-end <span class="text-text-3">{lists.lowend.length}</span></Tabs.Trigger>
				</Tabs.List>
				{#each Object.entries(lists) as [k, list] (k)}
					<Tabs.Content value={k} class="flex flex-col gap-1.5">
						{#if k === 'lowend'}
							<p class="m-0 px-2.5 text-[12px] text-text-3">
								Hand-ranked by BuildWatch on an RTX 5050 with 8 GB of VRAM and 16 GB of RAM. Order is BuildWatch's; scores are ours.
							</p>
						{/if}
						{#each list.slice(0, 10) as b (b.id)}
							<BuildRow build={b} />
						{/each}
						{#if list.length > 10}
							<a href="/builds" class="px-2.5 pt-1 font-semibold text-signal-hi">See all {list.length} →</a>
						{/if}
					</Tabs.Content>
				{/each}
			</Tabs.Root>
		</Card.Root>

		<!-- Side tile: activity -->
		<Card.Root class="[grid-area:side] self-start" data-reveal>
			<Card.Header>
				<Card.Title>Recent activity</Card.Title>
				<Button href="/activity" variant="ghost" size="sm">View all</Button>
			</Card.Header>
			{#if o.recentActivity.length}
				<div class="-mx-2.5 flex flex-col gap-1">
					{#each o.recentActivity as e (e.id)}
						<EventRow event={e} />
					{/each}
				</div>
			{:else}
				<EmptyState
					title="No activity yet"
					body={o.sync.lastRun ? 'The tracker has run but has not seen any commits or releases yet.' : 'The tracker has not finished its first sync. Commits and releases show up here.'}
				>
					{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
				</EmptyState>
			{/if}
			<p class="m-0 text-[12px] text-text-3">From the GitHub and Gitea APIs. Activity never changes a score.</p>
		</Card.Root>
	</div>
{/if}
