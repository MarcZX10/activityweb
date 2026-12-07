<script lang="ts">
	import LogoMark from './LogoMark.svelte';

	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import SearchIcon from '@lucide/svelte/icons/search';
	import MenuIcon from '@lucide/svelte/icons/menu';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import IconTip from './IconTip.svelte';
	import CommandPalette from './CommandPalette.svelte';
	import { nav, isActive } from './nav';
	import SunIcon from '@lucide/svelte/icons/sun';
	import MoonIcon from '@lucide/svelte/icons/moon';
	import { mode, setMode } from 'mode-watcher';
	import type { Overview } from '#lib/api.js';
	import { ago } from '#lib/format.js';

	// Website shell: a top bar with centred navigation, the page, and a footer.
	let { overview, children }: { overview: Overview | null; children: Snippet } = $props();

	let paletteOpen = $state(false);
	let menuOpen = $state(false);
	let now = $state(Date.now());
	$effect(() => {
		const t = setInterval(() => (now = Date.now()), 30_000);
		return () => clearInterval(t);
	});

	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	const sync = $derived(overview?.sync);
	const syncText = $derived.by(() => {
		if (!sync) return 'Loading…';
		if (__PREVIEW__) return 'Preview with a data snapshot. Live tracking runs on the server.';
		if (!sync.enabled) return 'Repo tracking is off';
		const r = sync.lastRun;
		if (!r) return 'Waiting for the first sync…';
		const failed = r.errors.length;
		const base = `Synced ${ago(r.finishedAt, now)}`;
		return failed ? `${base} · ${failed} of ${r.reposChecked} repos could not be read` : base;
	});

	const footer = [
		{ title: 'Builds', links: [{ href: '/', label: 'Overview' }, { href: '/builds', label: 'Every build' }, { href: '/activity', label: 'Activity' }] },
		{ title: 'Tools', links: [{ href: '/compare', label: 'Compare builds' }, { href: '/estimate', label: 'Will it run on my PC?' }] },
		{ title: 'About', links: [{ href: '/method', label: 'How scoring works' }, { href: 'https://github.com/exiledddev/activityweb', label: 'Source on GitHub' }] }
	];
</script>

<div class="flex min-h-dvh flex-col bg-stage">
	<!-- Top bar -->
	<header class="sticky top-0 z-40 border-b border-line bg-titlebar">
		<div class="site-container flex h-16 items-center gap-4">
			<a href="/" class="flex shrink-0 items-center gap-2.5" aria-label="actiVIty home">
				<LogoMark />
				<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
			</a>
			<nav aria-label="Main" class="mx-auto hidden items-center gap-1 phone:flex">
				{#each nav as n (n.href)}
					{@const active = isActive(page.url.pathname, n.href)}
					<a
						href={n.href}
						aria-current={active ? 'page' : undefined}
						class="flex h-9 items-center rounded-xs px-3 text-[14px] font-medium transition-colors duration-150 {active
							? 'bg-nav-on text-nav-on-text shadow-[inset_0_0_0_1px_var(--line)]'
							: 'text-text-2 hover:bg-hover hover:text-text'}"
					>
						{n.label}
					</a>
				{/each}
			</nav>
			<div class="ml-auto flex items-center gap-1 phone:ml-0">
				<IconTip text="Search · {isMac ? '⌘K' : 'Ctrl+K'}">
					{#snippet children(props)}
						<Button {...props} variant="ghost" size="icon" aria-label="Search" onclick={() => (paletteOpen = true)}>
							<SearchIcon strokeWidth={1.8} />
						</Button>
					{/snippet}
				</IconTip>
				<IconTip text={mode.current === 'dark' ? 'Light mode' : 'Dark mode'}>
					{#snippet children(props)}
						<Button
							{...props}
							variant="ghost"
							size="icon"
							aria-label={mode.current === 'dark' ? 'Switch to light mode' : 'Switch to dark mode'}
							onclick={() => setMode(mode.current === 'dark' ? 'light' : 'dark')}
						>
							{#if mode.current === 'dark'}<SunIcon strokeWidth={1.8} />{:else}<MoonIcon strokeWidth={1.8} />{/if}
						</Button>
					{/snippet}
				</IconTip>
				<Button href="/compare" variant="secondary" size="sm" class="hidden phone:inline-flex">Compare builds</Button>
				<Button variant="ghost" size="icon" class="phone:hidden" aria-label="Open the menu" onclick={() => (menuOpen = true)}>
					<MenuIcon strokeWidth={1.8} />
				</Button>
			</div>
		</div>
	</header>

	<main class="flex-1">
		{@render children()}
	</main>

	<!-- Footer -->
	<footer class="border-t border-line bg-toolbar-bg">
		<div class="site-container grid grid-cols-2 gap-8 py-12 md:grid-cols-[minmax(0,2fr)_repeat(3,minmax(0,1fr))]">
			<div class="col-span-2 flex flex-col gap-3 md:col-span-1">
				<a href="/" class="flex items-center gap-2.5">
					<LogoMark />
					<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
				</a>
				<p class="m-0 max-w-[36ch] text-[13px] text-text-2">
					Community GTA VI PC builds, scored from published weights, with every change kept.
				</p>
				{#if overview}
					<p class="m-0 text-[12.5px] text-text-3">
						<b class="text-text">{overview.counts.builds}</b> builds · <b class="text-text">{overview.sync.trackedRepos}</b> repos tracked ·
						<b class="text-text">{overview.counts.eventsLast7d}</b> changes this week
					</p>
				{/if}
			</div>
			{#each footer as col (col.title)}
				<div class="flex flex-col gap-2.5">
					<p class="type-group m-0">{col.title}</p>
					{#each col.links as l (l.href)}
						<a
							href={l.href}
							target={l.href.startsWith('http') ? '_blank' : undefined}
							rel={l.href.startsWith('http') ? 'noopener noreferrer' : undefined}
							class="w-fit text-[14px] text-text-2 transition-colors duration-150 hover:text-text">{l.label}</a
						>
					{/each}
				</div>
			{/each}
		</div>
		<div class="border-t border-line">
			<div class="site-container flex flex-wrap items-center justify-between gap-x-6 gap-y-1 py-4 text-[12px] text-text-3">
				<span>© 2026 actiVIty · Fan-made. Not affiliated with Rockstar Games.</span>
				<span>Legal inquiries: <a href="mailto:legal@nativecompute.net" class="font-semibold text-text-2 transition-colors duration-150 hover:text-text">legal@nativecompute.net</a></span>
				<span>{syncText}</span>
			</div>
		</div>
	</footer>
</div>

<Dialog.Root bind:open={menuOpen}>
	<Dialog.Content size="sm" class="left-4 top-4 translate-x-0 translate-y-0" aria-label="Menu">
		<Dialog.Header><Dialog.Title>Menu</Dialog.Title></Dialog.Header>
		<nav aria-label="Main" class="flex flex-col gap-0.5 p-3">
			{#each [{ href: '/', label: 'Overview' }, ...nav] as n (n.href)}
				{@const active = isActive(page.url.pathname, n.href)}
				<a
					href={n.href}
					aria-current={active ? 'page' : undefined}
					onclick={() => (menuOpen = false)}
					class="flex h-11 items-center rounded-xs px-3 text-[15px] font-medium transition-colors duration-150 {active
						? 'bg-nav-on text-nav-on-text shadow-[inset_0_0_0_1px_var(--line)]'
						: 'text-text-2 hover:bg-hover hover:text-text'}">{n.label}</a
				>
			{/each}
		</nav>
	</Dialog.Content>
</Dialog.Root>

<CommandPalette bind:open={paletteOpen} builds={overview?.builds ?? []} />
