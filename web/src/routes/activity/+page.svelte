<script lang="ts">
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { api, type ActivityEvent, type ActivityPage } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import { navigate } from '#lib/nav.js';
	import { page } from '$app/state';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	let extra = $state<ActivityEvent[]>([]);
	let next = $state<{ before: string; beforeId: string } | null>(null);
	let loading = $state(false);
	$effect(() => {
		// reset paging when filters change
		extra = [];
		next = data.page?.nextBefore && data.page.nextBeforeId
			? { before: data.page.nextBefore, beforeId: data.page.nextBeforeId }
			: null;
	});
	const events = $derived([...(data.page?.events ?? []), ...extra]);

	const kind = $derived(page.url.searchParams.get('kind') ?? 'all');
	const build = $derived(page.url.searchParams.get('build') ?? 'all');
	const builds = $derived(data.overview?.builds ?? []);

	function setFilter(k: string, v: string) {
		const u = new URL(page.url.href);
		if (v === 'all') u.searchParams.delete(k);
		else u.searchParams.set(k, v);
		navigate(u.pathname + u.search, { reset: false });
	}

	async function more() {
		if (!next) return;
		loading = true;
		const p = new URLSearchParams(page.url.search);
		p.set('before', next.before);
		p.set('beforeId', next.beforeId);
		p.set('limit', '50');
		try {
			const res = await api<ActivityPage>(fetch, `/activity?${p}`);
			extra = [...extra, ...res.events];
			next = res.nextBefore && res.nextBeforeId
				? { before: res.nextBefore, beforeId: res.nextBeforeId }
				: null;
		} finally {
			loading = false;
		}
	}

	const repos = $derived(data.page?.repos ?? []);
	const nameFor = (id: string | null) => builds.find((b) => b.id === id)?.name ?? id ?? '';
</script>

<svelte:head><title>Activity · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow="actiVIty / {data.overview?.counts.eventsLast7d ?? 0} changes this week" title="Activity">
		Commits, releases, tags and forks from every build's source repository, newest first. Activity is shown as it happened and never moves a score.
	</PageHeader>

	<div class="flex flex-wrap items-center justify-center gap-2" data-reveal>
		<Tabs.Root value={kind} onValueChange={(v) => setFilter('kind', v)}>
			<Tabs.List>
				<Tabs.Trigger value="all" class="h-7 px-[11px]">All</Tabs.Trigger>
				<Tabs.Trigger value="commit" class="h-7 px-[11px]">Commits</Tabs.Trigger>
				<Tabs.Trigger value="release" class="h-7 px-[11px]">Releases</Tabs.Trigger>
				<Tabs.Trigger value="tag" class="h-7 px-[11px]">Tags</Tabs.Trigger>
				<Tabs.Trigger value="fork" class="h-7 px-[11px]">Forks</Tabs.Trigger>
			</Tabs.List>
		</Tabs.Root>
		<Select.Root type="single" value={build} onValueChange={(v) => setFilter('build', v)}>
			<Select.Trigger class="h-[34px] w-[220px]" aria-label="Filter by build">
				<span>{build === 'all' ? 'All builds' : nameFor(build)}</span>
			</Select.Trigger>
			<Select.Content>
				<Select.Item value="all" label="All builds" />
				{#each builds.filter((b) => b.repo && b.repo.kind !== 'untracked') as b (b.id)}
					<Select.Item value={b.id} label={b.name} />
				{/each}
			</Select.Content>
		</Select.Root>
	</div>

	<Card.Root class="mx-auto w-full max-w-[820px]" data-reveal>
			{#if data.error}
				<p class="m-0 text-danger-hi">{data.error}</p>
			{:else if events.length}
				<div class="-mx-2.5 flex flex-col gap-1">
					{#each events as e (e.id)}<EventRow event={e} />{/each}
				</div>
				{#if next}
					<Button variant="secondary" class="self-start" onclick={more} disabled={loading} aria-busy={loading}>
						{#if loading}<span class="spin"></span>Loading…{:else}Load older activity{/if}
					</Button>
				{/if}
			{:else}
				<EmptyState
					title="No activity to show"
					body={data.page?.sync.lastRun ? 'Nothing matches these filters yet. Try All.' : 'The tracker has not finished its first sync. Commits and releases show up here.'}
				>
					{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
				</EmptyState>
			{/if}
		</Card.Root>

	<section class="mt-10 flex flex-col gap-[18px]" aria-labelledby="follow-heading">
		<div class="mx-auto flex max-w-[640px] flex-col items-center gap-2 text-center" data-reveal>
			<h2 id="follow-heading" class="type-title m-0 text-[28px]">What we follow</h2>
			<p class="m-0 text-[15px] text-text-2">
				Every build's source, checked every {Math.round((data.page?.sync.intervalSeconds ?? 300) / 60)} minutes.
				{#if data.page?.sync.lastRun}Last sync {ago(data.page.sync.lastRun.finishedAt)}.{/if}
			</p>
		</div>
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
			{#each repos as r (r.key)}
				<a
					href="/builds/{r.buildId}"
					data-reveal
					class="flex min-w-0 flex-col gap-1 rounded-md border border-line bg-panel p-3.5 transition-colors duration-150 hover:border-line-strong"
				>
					<span class="flex justify-between gap-3 text-[14px]">
						<span class="truncate font-semibold">{r.buildName ?? nameFor(r.buildId)}{r.retired ? ' (retired)' : ''}</span>
						<span class="shrink-0 text-[12px] text-text-3">{r.kind === 'github' ? 'GitHub' : r.kind === 'gitea' ? 'Gitea' : 'Not trackable'}</span>
					</span>
					<span class="line-clamp-2 text-[12px] text-text-3" title={r.lastError ?? r.untrackedReason ?? ''}>
						{#if r.kind === 'untracked'}{r.untrackedReason}{:else if r.lastError}Could not read it on the last check{:else if r.lastOkAt}Read {ago(r.lastOkAt)}{:else}Not checked yet{/if}
					</span>
				</a>
			{/each}
		</div>
	</section>
</div>
