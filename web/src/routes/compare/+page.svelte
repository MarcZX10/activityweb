<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Cover from '#lib/components/app/Cover.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { navigate } from '#lib/nav.js';
	import { page } from '$app/state';
	import { num, vendorLabel, osLabel, basisLabel, buildIcons } from '#lib/format.js';
	import type { BuildDetail } from '#lib/api.js';
	import ArrowLeftRightIcon from '@lucide/svelte/icons/arrow-left-right';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const builds = $derived(data.overview?.builds ?? []);
	const sides = $derived([data.left, data.right] as (BuildDetail | null)[]);

	function pick(side: 'a' | 'b', id: string) {
		const u = new URL(page.url.href);
		u.searchParams.set(side, id);
		if (!u.searchParams.get(side === 'a' ? 'b' : 'a')) u.searchParams.set(side === 'a' ? 'b' : 'a', (side === 'a' ? data.b : data.a) ?? '');
		navigate(u.pathname + u.search, { reset: false });
	}
	function swap() {
		const u = new URL(page.url.href);
		u.searchParams.set('a', data.b ?? '');
		u.searchParams.set('b', data.a ?? '');
		navigate(u.pathname + u.search, { reset: false });
	}

	type Row = { label: string; get: (b: BuildDetail) => number | null; unit?: string; digits?: number; lowerIsBetter?: boolean; hint?: string };
	const bench = (b: BuildDetail) => b.benchmarks[0] ?? null;
	const groups: { title: string; rows: Row[] }[] = [
		{
			title: 'Score',
			rows: [
				{ label: 'actiVIty score', get: (b) => b.score?.value ?? null },
				...(['performance', 'pacing', 'stability', 'graphics', 'story'] as const).map((k) => ({
					label: { performance: 'Performance', pacing: 'Frame pacing', stability: 'Stability', graphics: 'Graphics', story: 'Story progress' }[k],
					get: (b: BuildDetail) => b.score?.parts.find((p) => p.key === k)?.value ?? null,
					digits: 0
				})),
				{ label: 'BuildWatch score', get: (b) => b.reportedScore }
			]
		},
		{
			title: 'Frame rate',
			rows: [
				{ label: 'Average', get: (b) => bench(b)?.avgFps ?? b.metrics?.fps ?? null, unit: 'FPS', digits: 1 },
				{ label: 'Median', get: (b) => bench(b)?.medianFps ?? null, unit: 'FPS', digits: 1 },
				{ label: '1% low', get: (b) => bench(b)?.low1Fps ?? null, unit: 'FPS', digits: 1 },
				{ label: 'Highest', get: (b) => bench(b)?.maxFps ?? null, unit: 'FPS', digits: 1 }
			]
		},
		{
			title: 'Frame times',
			rows: [
				{ label: 'Median frame', get: (b) => bench(b)?.medianMs ?? null, unit: 'ms', digits: 1, lowerIsBetter: true },
				{ label: '99th percentile', get: (b) => bench(b)?.p99Ms ?? null, unit: 'ms', digits: 1, lowerIsBetter: true },
				{
					label: 'Frames over 50 ms',
					get: (b) => {
						const x = bench(b);
						return x?.over50Ms != null && x.totalFrames ? (x.over50Ms / x.totalFrames) * 100 : null;
					},
					unit: '%',
					lowerIsBetter: true
				},
				{ label: 'Frames logged', get: (b) => bench(b)?.totalFrames ?? null }
			]
		}
	];

	function fmt(v: number | null, r: Row) {
		if (v === null) return 'Not measured';
		const n = r.digits ? (Number.isInteger(v) ? String(v) : v.toFixed(r.digits)) : num(v);
		return r.unit ? (r.unit === '%' ? `${n}%` : `${n} ${r.unit}`) : n;
	}
	function better(r: Row, i: number) {
		const [x, y] = sides.map((s) => (s ? r.get(s) : null));
		if (x === null || y === null || x === y) return false;
		const mine = i === 0 ? x : y;
		const other = i === 0 ? y : x;
		return r.lowerIsBetter ? mine < other : mine > other;
	}
	const rigs = $derived(sides.map((s) => (s ? bench(s)?.gpu ?? null : null)));
	const sameRig = $derived(rigs[0] && rigs[1] ? rigs[0].replace(/\s*\d+GB.*$/i, '') === rigs[1].replace(/\s*\d+GB.*$/i, '') : null);
</script>

<svelte:head><title>Compare · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow="actiVIty / compare" title="Compare two builds">
		Side by side, from the same database as every other page. Bold marks the better figure in each row.
	</PageHeader>

	<div class="mx-auto grid w-full max-w-[820px] grid-cols-1 items-center gap-3 md:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]" data-reveal>
		{#each [['a', data.a], ['b', data.b]] as [side, id], i (side)}
			{#if i === 1}
				<Button variant="ghost" size="icon" aria-label="Swap the two builds" onclick={swap} class="justify-self-center"><ArrowLeftRightIcon strokeWidth={1.8} /></Button>
			{/if}
			<Select.Root type="single" value={id ?? ''} onValueChange={(v) => pick(side as 'a' | 'b', v)}>
				<Select.Trigger aria-label={side === 'a' ? 'First build' : 'Second build'}>
					<span>{builds.find((x) => x.id === id)?.name ?? 'Pick a build'}</span>
				</Select.Trigger>
				<Select.Content>
					{#each builds as b (b.id)}<Select.Item value={b.id} label="{b.name} · {b.score?.value ?? '–'}" />{/each}
				</Select.Content>
			</Select.Root>
		{/each}
	</div>

	{#if sameRig === false}
		<p class="m-0 mx-auto max-w-[820px] rounded-md border border-line bg-panel-2 px-3.5 py-3 text-center text-[13px] text-text-2" data-reveal>
			These benchmarks ran on different graphics cards ({rigs[0]} and {rigs[1]}), so frame rates are not a like-for-like comparison.
		</p>
	{/if}

	<div class="grid grid-cols-2 gap-[18px]">
		{#each sides as s, i (i)}
			<Card.Root href={s ? `/builds/${s.id}` : undefined} data-reveal>
				{#if s}
					<div class="flex items-center gap-3">
						<Cover id={s.id} name={s.name} icons={buildIcons(s)} />
						<div class="min-w-0">
							<p class="type-heading m-0 truncate">{s.name}</p>
							<p class="m-0 truncate text-[12px] text-text-3">{s.author} · {vendorLabel(s.vendors)} · {osLabel(s.os)}</p>
						</div>
					</div>
					<p class="type-number m-0">{s.score?.value ?? '–'}</p>
					<Confidence score={s.score} />
					<p class="m-0 text-[12px] text-text-3">{s.status} · {s.verified ? 'Verified' : 'Estimated'} · {bench(s)?.gpu ?? 'No benchmark'}</p>
				{:else}
					<p class="m-0 text-text-3">Pick a build.</p>
				{/if}
			</Card.Root>
		{/each}
	</div>

	{#each groups as g (g.title)}
		<Card.Root class="gap-0 py-3" data-reveal>
			<p class="type-heading m-0 pb-2">{g.title}</p>
			{#each g.rows as r (r.label)}
				<div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)_minmax(0,1fr)] items-center gap-3 border-b border-line py-2.5 text-[14px] last:border-0">
					<span class="tabular-nums {better(r, 0) ? 'font-bold text-text' : 'text-text-2'}">{sides[0] ? fmt(r.get(sides[0]), r) : '–'}</span>
					<span class="text-center text-[12px] text-text-3">{r.label}</span>
					<span class="text-right tabular-nums {better(r, 1) ? 'font-bold text-text' : 'text-text-2'}">{sides[1] ? fmt(r.get(sides[1]), r) : '–'}</span>
				</div>
			{/each}
		</Card.Root>
	{/each}

	<Card.Root class="gap-0 py-3" data-reveal>
		<p class="type-heading m-0 pb-2">Where each part comes from</p>
		{#each ['performance', 'pacing', 'stability', 'graphics', 'story'] as k (k)}
			<div class="grid grid-cols-2 gap-6 border-b border-line py-2.5 text-[12px] text-text-3 last:border-0">
				{#each sides as s, i (i)}
					{@const p = s?.score?.parts.find((x) => x.key === k)}
					<span class={i === 1 ? 'text-right' : ''}><b class="font-semibold text-text-2">{p?.label}</b> · {p?.basis ? `${basisLabel(p.basis)} · ` : ''}{p?.note}</span>
				{/each}
			</div>
		{/each}
	</Card.Root>
</div>
