<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import SearchIcon from '@lucide/svelte/icons/search';
	import MenuIcon from '@lucide/svelte/icons/menu';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import IconTip from './IconTip.svelte';
	import CommandPalette from './CommandPalette.svelte';
	import { nav, settingsNav, isActive } from './nav';
	import type { Overview } from '#lib/api.js';
	import { ago } from '#lib/format.js';

	let { overview, children }: { overview: Overview | null; children: Snippet } = $props();

	let paletteOpen = $state(false);
	let menuOpen = $state(false);
	let now = $state(Date.now());
	$effect(() => {
		const t = setInterval(() => (now = Date.now()), 30_000);
		return () => clearInterval(t);
	});

	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	const crumb = $derived(
		[...nav, settingsNav].find((n) => isActive(page.url.pathname, n.href))?.label ?? ''
	);
	const settingsActive = $derived(isActive(page.url.pathname, settingsNav.href));
	const sync = $derived(overview?.sync);
	const syncText = $derived.by(() => {
		if (!sync) return 'Loading…';
		if (__PREVIEW__) return 'Preview with a data snapshot · live tracking runs on the server';
		if (!sync.enabled) return 'Repo tracking is off';
		const r = sync.lastRun;
		if (!r) return 'Waiting for the first sync…';
		const failed = r.errors.length;
		const base = `Synced ${ago(r.finishedAt, now)}`;
		return failed ? `${base} · ${failed} of ${r.reposChecked} repos could not be read` : base;
	});
</script>

<div class="grid min-h-dvh grid-rows-[52px_minmax(0,1fr)] bg-void">
	<!-- Title bar -->
	<header class="sticky top-0 z-40 flex items-center gap-3 border-b border-line bg-titlebar px-3.5">
		<Button variant="ghost" size="icon" class="phone:hidden" aria-label="Open the menu" onclick={() => (menuOpen = true)}>
			<MenuIcon strokeWidth={1.8} />
		</Button>
		<a href="/" class="flex min-w-0 items-center gap-2.5" aria-label="actiVIty overview">
			<span class="mesh-mark grain" aria-hidden="true"></span>
			<span class="text-[14px] font-bold [font-stretch:112%]">actiVIty</span>
		</a>
		{#if crumb}
			<span class="hidden min-w-0 items-center gap-2.5 text-[13px] text-text-3 phone:flex">
				<span class="text-line-strong">/</span><span class="truncate">{crumb}</span>
			</span>
		{/if}
		<div class="ml-auto flex flex-1 justify-end phone:justify-center">
			<button
				type="button"
				onclick={() => (paletteOpen = true)}
				class="hidden h-[34px] w-full max-w-[380px] items-center gap-2.5 rounded-sm border border-line bg-sunken pl-3 pr-2.5 text-[13px] font-medium text-text-3 transition-colors duration-150 hover:border-line-strong hover:text-text-2 phone:flex"
			>
				<SearchIcon class="size-4" strokeWidth={1.8} />
				<span class="flex-1 text-left">Search or jump to…</span>
				<kbd>{isMac ? '⌘K' : 'Ctrl K'}</kbd>
			</button>
			<IconTip text="Search · {isMac ? '⌘K' : 'Ctrl+K'}">
				{#snippet children(props)}
					<Button {...props} variant="ghost" size="icon" class="phone:hidden" aria-label="Search" onclick={() => (paletteOpen = true)}>
						<SearchIcon strokeWidth={1.8} />
					</Button>
				{/snippet}
			</IconTip>
		</div>
		<div class="hidden w-[120px] phone:block"></div>
	</header>

	<div class="grid min-h-0 grid-cols-1 phone:grid-cols-[232px_minmax(0,1fr)]">
		<!-- Sidebar -->
		<nav aria-label="Main" class="sticky top-[52px] hidden h-[calc(100dvh-52px)] flex-col gap-0.5 border-r border-line bg-side-bg px-3 py-3.5 phone:flex">
			{@render navLinks()}
		</nav>

		<div class="flex min-h-[calc(100dvh-52px)] min-w-0 flex-col bg-stage">
			<main class="flex-1">
				{@render children()}
			</main>
			<!-- Status bar: state in words, never a dot (R-070) -->
			<footer class="flex min-h-[38px] flex-wrap items-center gap-x-[18px] gap-y-1 border-t border-line bg-toolbar-bg px-4 py-2 text-[12.5px] text-text-2">
				{#if overview}
					<span><b class="text-text">{overview.counts.builds}</b> builds</span>
					<span><b class="text-text">{overview.sync.trackedRepos}</b> repos tracked</span>
					<span><b class="text-text">{overview.counts.eventsLast7d}</b> changes this week</span>
				{/if}
				<span class="ml-auto">{syncText}</span>
			</footer>
		</div>
	</div>
</div>

{#snippet navLinks()}
	{#each nav as n (n.href)}
		{@const active = isActive(page.url.pathname, n.href)}
		<a
			href={n.href}
			aria-current={active ? 'page' : undefined}
			onclick={() => (menuOpen = false)}
			class="flex h-[38px] items-center gap-2.5 rounded-xs px-2.5 text-[14px] font-medium transition-colors duration-150 {active
				? 'bg-nav-on text-nav-on-text shadow-[inset_0_0_0_1px_var(--line)]'
				: 'text-text-2 hover:bg-hover hover:text-text'}"
		>
			<n.icon class="size-[18px]" strokeWidth={1.8} />
			<span class="flex-1 truncate">{n.label}</span>
			{#if n.href === '/builds' && overview}<span class="text-[11px] font-semibold text-text-3">{overview.counts.builds}</span>{/if}
		</a>
	{/each}
	<div class="mt-auto flex flex-col gap-0.5 border-t border-line pt-2.5">
		<a
			href={settingsNav.href}
			aria-current={settingsActive ? 'page' : undefined}
			onclick={() => (menuOpen = false)}
			class="flex h-[38px] items-center gap-2.5 rounded-xs px-2.5 text-[14px] font-medium transition-colors duration-150 {settingsActive
				? 'bg-nav-on text-nav-on-text shadow-[inset_0_0_0_1px_var(--line)]'
				: 'text-text-2 hover:bg-hover hover:text-text'}"
		>
			<settingsNav.icon class="size-[18px]" strokeWidth={1.8} />
			{settingsNav.label}
		</a>
		<p class="m-0 px-2.5 pt-2 text-[11px] leading-snug text-text-3">
			Fan-made tracker. Started from BuildWatch VI data; every score is recomputed here.
		</p>
	</div>
{/snippet}

<Dialog.Root bind:open={menuOpen}>
	<Dialog.Content size="sm" class="left-4 top-4 h-[calc(100dvh-32px)] translate-x-0 translate-y-0" aria-label="Menu">
		<Dialog.Header><Dialog.Title>Menu</Dialog.Title></Dialog.Header>
		<nav aria-label="Main" class="flex flex-1 flex-col gap-0.5 p-3">
			{@render navLinks()}
		</nav>
	</Dialog.Content>
</Dialog.Root>

<CommandPalette bind:open={paletteOpen} builds={overview?.builds ?? []} />
