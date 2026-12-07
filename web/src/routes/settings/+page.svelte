<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { userPrefersMode, setMode } from 'mode-watcher';
	import { prefs, type RaceLayout } from '#lib/prefs.svelte.js';
	import { ago, date } from '#lib/format.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const sync = $derived(data.overview?.sync);
</script>

<svelte:head><title>Settings · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<div class="mx-auto flex w-full max-w-[680px] flex-col gap-[18px]">
	<PageHeader eyebrow="actiVIty / settings" title="Settings" />

	<p class="type-eyebrow" data-reveal>Appearance</p>
	<Card.Root data-reveal>
		<div class="flex flex-wrap items-center justify-between gap-3">
			<div>
				<p class="m-0 font-semibold">Theme</p>
				<p class="m-0 text-[13px] text-text-2">Follows your system unless you pick one.</p>
			</div>
			<Tabs.Root value={userPrefersMode.current} onValueChange={(v) => setMode(v as 'system' | 'light' | 'dark')}>
				<Tabs.List>
					<Tabs.Trigger value="system">System</Tabs.Trigger>
					<Tabs.Trigger value="light">Light</Tabs.Trigger>
					<Tabs.Trigger value="dark">Dark</Tabs.Trigger>
				</Tabs.List>
			</Tabs.Root>
		</div>
		<div class="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
			<div>
				<p class="m-0 font-semibold">Race listing</p>
				<p class="m-0 text-[13px] text-text-2">Expanded shows download and source buttons on each build. Compact is just the ranking.</p>
			</div>
			<Tabs.Root value={prefs.raceLayout} onValueChange={(v) => (prefs.raceLayout = v as RaceLayout)}>
				<Tabs.List>
					<Tabs.Trigger value="expanded">Expanded</Tabs.Trigger>
					<Tabs.Trigger value="compact">Compact</Tabs.Trigger>
				</Tabs.List>
			</Tabs.Root>
		</div>
	</Card.Root>

	<p class="type-eyebrow" data-reveal>Tracking</p>
	<Card.Root data-reveal>
		{#if sync}
			<Facts
				items={[
					['Repo tracking', sync.enabled ? 'On' : 'Off'],
					['Checks every', `${Math.round(sync.intervalSeconds / 60)} minutes`],
					['Repos followed', sync.trackedRepos],
					["Sources that can't be followed", sync.untrackedRepos],
					['Last sync', sync.lastRun ? `${ago(sync.lastRun.finishedAt)} · ${date(sync.lastRun.finishedAt, true)}` : 'Not yet'],
					['Repos read on the last sync', sync.lastRun ? `${sync.lastRun.reposChecked - sync.lastRun.errors.length} of ${sync.lastRun.reposChecked}` : '–'],
					['Started from', sync.seededFrom ?? '–']
				]}
			/>
			{#if sync.lastRun?.errors.length}
				<details class="text-[12px] text-text-3">
					<summary class="cursor-pointer font-semibold text-text-2">Why some repos could not be read</summary>
					<ul class="m-0 mt-2 flex flex-col gap-1 pl-4">
						{#each sync.lastRun.errors as e, i (i)}<li class="break-words">{e}</li>{/each}
					</ul>
				</details>
			{/if}
		{:else}
			<p class="m-0 text-text-3">Can't reach the server.</p>
		{/if}
	</Card.Root>
</div>
</div>
