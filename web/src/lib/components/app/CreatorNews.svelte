<script lang="ts">
	import { onMount } from 'svelte';
	import { mode } from 'mode-watcher';
	import { api } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import CreatorChip from './CreatorChip.svelte';
	import HeartIcon from '@lucide/svelte/icons/heart';
	import RepeatIcon from '@lucide/svelte/icons/repeat-2';
	import MessageIcon from '@lucide/svelte/icons/message-circle';

	interface Post {
		id: string;
		handle: string;
		name: string;
		avatarUrl: string | null;
		text: string;
		createdAt: string;
		url: string;
		likes: number;
		reposts: number;
		replies: number;
	}
	interface NewsFeed {
		enabled: boolean;
		handles: string[];
		posts: Post[];
	}

	const fallbackHandles = ['nathanRdev', 'tlafinas'];

	// null = loading; then either the server's posts or X's own embedded timelines.
	let feed = $state<NewsFeed | null>(null);
	let embedHost = $state<HTMLElement | null>(null);
	let embedsFailed = $state(false);

	const handles = $derived(feed?.handles?.length ? feed.handles : fallbackHandles);
	const native = $derived(!!feed?.enabled && feed.posts.length > 0);

	onMount(() => {
		api<NewsFeed>(fetch, '/news')
			.then((f) => (feed = f))
			.catch(() => (feed = { enabled: false, handles: fallbackHandles, posts: [] }));
	});

	// X's widget script turns the timeline links into embedded feeds.
	function loadWidgets(host: HTMLElement) {
		const w = window as unknown as { twttr?: { widgets?: { load: (el?: HTMLElement) => void } } };
		if (w.twttr?.widgets) {
			w.twttr.widgets.load(host);
		} else if (!document.getElementById('x-widgets')) {
			const s = document.createElement('script');
			s.id = 'x-widgets';
			s.async = true;
			s.src = 'https://platform.twitter.com/widgets.js';
			s.onerror = () => (embedsFailed = true);
			document.head.appendChild(s);
		}
		// If nothing rendered (blocked script, privacy extension, X outage), show plain follow cards.
		setTimeout(() => {
			if (!host.querySelector('iframe')) embedsFailed = true;
		}, 8000);
	}

	$effect(() => {
		// Re-run on theme changes too: the timelines are re-created in the new theme.
		void mode.current;
		if (feed && !native && embedHost && !embedsFailed) loadWidgets(embedHost);
	});

	function short(n: number): string {
		return n >= 1000 ? `${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : String(n);
	}
</script>

<section class="flex flex-col items-center gap-3 pt-24 text-center" data-reveal>
	<p class="type-eyebrow">From the creators</p>
	<h2 class="type-title m-0">Latest on X</h2>
	<p class="m-0 max-w-[56ch] text-[15px] text-text-2">News and progress notes straight from the people behind actiVIty.</p>
</section>

{#if feed === null}
	<div class="mx-auto mt-8 grid w-full max-w-[1000px] grid-cols-1 gap-[18px] md:grid-cols-2" aria-busy="true">
		{#each [0, 1] as i (i)}<div class="race-item h-40 animate-pulse"></div>{/each}
	</div>
{:else if native}
	<div class="mx-auto mt-8 grid w-full max-w-[1000px] grid-cols-1 gap-[18px] md:grid-cols-2" data-reveal>
		{#each feed.posts.slice(0, 6) as p (p.id)}
			<a href={p.url} target="_blank" rel="noopener noreferrer" class="race-item flex flex-col gap-3 p-4 text-left">
				<span class="flex items-center gap-2.5">
					{#if p.avatarUrl}
						<img src={p.avatarUrl} alt="" width="36" height="36" loading="lazy" referrerpolicy="no-referrer" class="size-9 rounded-full bg-sunken object-cover" />
					{/if}
					<span class="flex min-w-0 flex-col">
						<span class="truncate text-[14px] font-semibold text-text">{p.name}</span>
						<span class="truncate text-[12px] text-text-3">@{p.handle} · {ago(p.createdAt)}</span>
					</span>
				</span>
				<p class="m-0 whitespace-pre-line break-words text-[14px] text-text-2">{p.text}</p>
				<span class="mt-auto flex gap-4 text-[12px] text-text-3 [&_svg]:size-3.5">
					<span class="inline-flex items-center gap-1"><MessageIcon aria-hidden="true" />{short(p.replies)}<span class="sr-only">replies</span></span>
					<span class="inline-flex items-center gap-1"><RepeatIcon aria-hidden="true" />{short(p.reposts)}<span class="sr-only">reposts</span></span>
					<span class="inline-flex items-center gap-1"><HeartIcon aria-hidden="true" />{short(p.likes)}<span class="sr-only">likes</span></span>
				</span>
			</a>
		{/each}
	</div>
{:else}
	<div bind:this={embedHost} class="mx-auto mt-8 grid w-full max-w-[1000px] grid-cols-1 gap-[18px] md:grid-cols-2" data-reveal>
		{#each handles as handle (handle)}
			<div class="race-item flex flex-col gap-3 p-4">
				<CreatorChip {handle} />
				{#if embedsFailed}
					<p class="m-0 text-[13px] text-text-2">Posts couldn't load here. Read them on X.</p>
					<a href="https://x.com/{handle}" target="_blank" rel="noopener noreferrer" class="w-fit font-semibold text-signal-hi">Open @{handle} on X →</a>
				{:else}
					{#key mode.current}
						<a
							class="twitter-timeline"
							data-theme={mode.current === 'dark' ? 'dark' : 'light'}
							data-height="460"
							data-chrome="noheader nofooter noborders transparent"
							data-dnt="true"
							href="https://twitter.com/{handle}">Posts by @{handle}</a
						>
					{/key}
				{/if}
			</div>
		{/each}
	</div>
{/if}
