<script lang="ts">
	import Metrics from '#lib/components/app/Metrics.svelte';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Table } from '#lib/components/ui/table/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import ScoreBreakdown from '#lib/components/app/ScoreBreakdown.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import FpsBars from '#lib/components/app/FpsBars.svelte';
	import LineChart from '#lib/components/app/LineChart.svelte';
	import { reveal, countUp } from '#lib/components/app/motion.js';
	import { ago, date, num, osLabel, vendorLabel, pct, fps, oldReportsText } from '#lib/format.js';
	import ExternalIcon from '@lucide/svelte/icons/external-link';
	import ImageIcon from '@lucide/svelte/icons/image';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import GaugeIcon from '@lucide/svelte/icons/gauge';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const b = $derived(data.build);
	const bench = $derived(b.benchmarks[0] ?? null);
	let view = $state('overview');
	let imageOpen = $state(false);
	let imageIndex = $state(0);

	const sourceUrl = $derived(b.repo?.webUrl ?? b.repoUrl);
	// A source archive (a .zip on a file host, gofile) is a download, not a page to open.
	const isArchive = (url: string) => {
		try {
			const u = new URL(url);
			return u.hostname === 'gofile.io' || u.hostname.endsWith('fluxerusercontent.com') || /\.(zip|7z|rar|tar\.gz|tgz)$/i.test(u.pathname);
		} catch {
			return false;
		}
	};
	const sourceLabel = $derived(
		!sourceUrl
			? null
			: isArchive(sourceUrl)
				? 'Source code'
				: b.repo?.kind === 'untracked'
					? `Open on ${b.repo.host}`
					: `Open source on ${b.repo?.host ?? 'the web'}`
	);

	const historySeries = $derived([
		{
			name: 'actiVIty score',
			color: 'var(--chart-1)',
			points: b.history.map((h) => ({ x: new Date(h.recordedAt).getTime(), y: h.derivedScore, label: date(h.recordedAt, true) }))
		},
		{
			name: 'Old score (hand-typed)',
			color: 'var(--chart-2)',
			dashed: true,
			points: b.history.map((h) => ({ x: new Date(h.recordedAt).getTime(), y: h.reportedScore, label: date(h.recordedAt, true) }))
		}
	]);

	// Memory over the run: RAM and VRAM where the run logged both (`memoryTimeline`), else VRAM alone
	// (`vramGrowth`, the old bench reports).
	const memChart = $derived.by(() => {
		const t = bench?.detail?.memoryTimeline;
		if (t?.points.length) {
			const points = t.points.map((p) => ({ label: p.label, vram: p.vramGb ?? null, ram: p.ramGb ?? null }));
			return { points, budgetGb: t.budgetGb ?? null, subtitle: t.subtitle, minY: undefined as number | undefined, maxY: undefined as number | undefined };
		}
		const v = bench?.detail?.vramGrowth;
		if (v?.points.length) {
			return { points: v.points.map((p) => ({ label: p.label, vram: p.gb as number | null, ram: null as number | null })), budgetGb: v.budgetGb ?? null, subtitle: v.subtitle, minY: v.minY, maxY: v.maxY };
		}
		return null;
	});
	const memSeries = $derived(
		memChart
			? [
					{ name: 'Video memory (VRAM)', color: 'var(--chart-1)', points: memChart.points.map((p, i) => ({ x: i, y: p.vram, label: p.label })) },
					...(memChart.points.some((p) => p.ram !== null)
						? [{ name: 'Game memory (RAM)', color: 'var(--chart-2)', points: memChart.points.map((p, i) => ({ x: i, y: p.ram, label: p.label })) }]
						: [])
				]
			: []
	);
	const memTicks = $derived.by(() => {
		if (!memChart) return [];
		const all = memChart.points.flatMap((p) => [p.vram, p.ram]).filter((v): v is number => v !== null);
		const lo = memChart.minY ?? 0;
		const hi = memChart.maxY ?? Math.ceil(Math.max(...all, memChart.budgetGb ?? 0) + 1);
		const step = (hi - lo) / 4;
		return Array.from({ length: 5 }, (_, i) => Math.round((lo + i * step) * 10) / 10);
	});
	const memPeak = (k: 'vram' | 'ram') => {
		const v = (memChart?.points ?? []).map((p) => p[k]).filter((x): x is number => x !== null);
		return v.length ? Math.max(...v) : null;
	};

	const rt = $derived(bench?.detail?.rayTracing ?? null);
	const mem = $derived(bench?.detail?.memory ?? null);
	const rtCost = $derived(
		rt?.onFps && rt?.offFps ? `${Math.round((1 - rt.onFps / rt.offFps) * 100)}% fewer frames with it on` : null
	);
	/** "12 MB" from a number or numeric string; undefined hides the row in `Facts`. */
	const mb = (v: number | string | undefined) => (v === undefined || v === '' ? undefined : `${num(Number(v))} MB`);
	const pair = (on: number | undefined, off: number | undefined, unit: string) => {
		const d = unit === 'ms' ? 1 : 0;
		return on === undefined && off === undefined ? undefined : `${num(on, d)} / ${num(off, d)} ${unit}`;
	};

	const sourceNames: Record<string, string> = {
		'buildwatch-import': 'Old bench reports',
		editor: 'Editor',
		benchmark: 'Benchmark'
	};
	const rigLine = $derived(
		bench ? [bench.gpu, bench.cpu, bench.ram].filter(Boolean).join(' · ') : ''
	);
</script>

<svelte:head><title>{b.name} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
		<PageHeader eyebrow="Builds / {b.author}" title={b.name}>
			{#if b.removedAt}
				<p class="m-0">Retired on {date(b.removedAt)}. {oldReportsText(b.removedNote)}</p>
			{:else}
				<p class="m-0"><Metrics text={b.summary} /></p>
			{/if}
			{#snippet actions()}
				{#if sourceUrl}
					<Button href={sourceUrl} target="_blank" rel="noopener noreferrer" variant="secondary">
						<ExternalIcon strokeWidth={1.8} />{sourceLabel}
					</Button>
				{/if}
				<Button href="/compare?a={b.id}">Compare with another build</Button>
			{/snippet}
		</PageHeader>

		<div class="flex flex-wrap justify-center gap-1.5" data-reveal>
			<Badge variant="tag">{vendorLabel(b.vendors)}</Badge>
			<Badge variant="tag">{osLabel(b.os)}</Badge>
			<Badge variant="tag">{b.status ?? 'Unknown'}</Badge>
			<Badge variant={b.verified ? 'tag-1' : 'tag-2'}>{b.verified ? 'Verified by a tester' : 'Estimated, not tested'}</Badge>
			{#if bench}<Badge variant="tag">Benchmarked</Badge>{/if}
			{#if b.lowEnd}<Badge variant="tag">Low-end #{b.lowEnd.rank}</Badge>{/if}
		</div>

		<Tabs.Root bind:value={view} class="gap-[18px]">
			<div class="flex justify-center" data-reveal>
				<Tabs.List class="mx-auto">
					<Tabs.Trigger value="overview">Overview</Tabs.Trigger>
					<Tabs.Trigger value="benchmark">Benchmark</Tabs.Trigger>
					<Tabs.Trigger value="history">History <span class="text-text-3">{b.history.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="activity">Activity <span class="text-text-3">{b.events.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="images">Images <span class="text-text-3">{b.images.length}</span></Tabs.Trigger>
				</Tabs.List>
			</div>

			<!-- Overview -->
			<Tabs.Content value="overview" class="grid grid-cols-1 gap-[18px] xl:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
				<Card.Root data-reveal>
					<p class="type-eyebrow">actiVIty score</p>
					<div class="flex items-end gap-3">
						<p class="type-number m-0" use:countUp={b.score?.value ?? null}>{b.score?.value ?? '–'}</p>
						<p class="m-0 pb-1 text-text-2">out of 100</p>
					</div>
					<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[13px] text-text-2">
						<Confidence score={b.score} />
						<span>·</span>
						<span>actiVIty had {b.reportedScore ?? 'no score'}</span>
						{#if b.rank}<span>· Rank {b.rank}</span>{/if}
					</div>
					{#if b.score}
						<ScoreBreakdown score={b.score} />
					{/if}
					<a href="/method" class="mt-auto font-semibold text-signal-hi">How this is measured →</a>
				</Card.Root>

				<div class="flex min-w-0 flex-col gap-[18px]">
					<Card.Root data-reveal>
						<Card.Title>About this build</Card.Title>
						<p class="m-0 whitespace-pre-line text-text-2"><Metrics text={b.details || b.summary} /></p>
						<p class="m-0 text-[12px] text-text-3">Text imported from old bench reports on {date(b.updatedAt)}. Ranks it mentions are from those reports, not current.</p>
					</Card.Root>
					{#if b.pros.length || b.cons.length}
						<div class="grid grid-cols-1 gap-[18px] lg:grid-cols-2">
							<Card.Root data-reveal>
								<Card.Title>What works</Card.Title>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.pros as p, i (i)}<li><Metrics text={p} /></li>{/each}
								</ul>
								{#if !b.pros.length}<p class="m-0 text-text-3">Nothing listed.</p>{/if}
							</Card.Root>
							<Card.Root data-reveal>
								<Card.Title>What's blocking</Card.Title>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.cons as c, i (i)}<li><Metrics text={c} /></li>{/each}
								</ul>
								{#if !b.cons.length}<p class="m-0 text-text-3">Nothing listed.</p>{/if}
							</Card.Root>
						</div>
					{/if}
				</div>

				<section class="flex flex-col gap-[18px] pt-6 xl:col-span-2" aria-labelledby="glance-title">
					<div class="mx-auto flex max-w-[62ch] flex-col items-center gap-1.5 text-center" data-reveal>
						<h2 id="glance-title" class="type-section m-0">At a glance</h2>
						<p class="m-0 text-[14px] text-text-2">The numbers behind this build and where its source lives.</p>
					</div>
					<div class="grid grid-cols-1 items-start gap-[18px] lg:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>Facts</Card.Title>
							<Facts
			items={[
				['actiVIty score', b.score?.value ?? null],
				['Measured weight', b.score ? pct(b.score.coverage * 100) : null],
				['Old score', b.reportedScore],
				['Status', b.status],
				['Tested', b.verified ? 'Verified' : 'Estimated'],
				['Vendor', vendorLabel(b.vendors)],
				['System', osLabel(b.os)],
				['Average FPS', b.benchmark?.avgFps ?? b.metrics?.fps ?? null],
				['Stability', b.metrics?.stability !== null && b.metrics?.stability !== undefined ? `${b.metrics.stability}%` : null],
				['Graphics', b.metrics?.graphics !== null && b.metrics?.graphics !== undefined ? `${b.metrics.graphics}%` : null],
				['Story', b.metrics?.story !== null && b.metrics?.story !== undefined ? `${b.metrics.story}%` : null],
				['First recorded', date(b.createdAt)],
				['Last changed', date(b.updatedAt)]
			]}
		/>
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>Source</Card.Title>
							<Facts
			items={[
				['Host', b.repoHost ?? 'Private'],
				['Tracking', !b.repo ? 'Not possible' : b.repo.kind === 'untracked' ? 'Not possible' : b.repo.kind === 'github' ? 'GitHub API' : 'Gitea API'],
				['Last activity', b.repo?.lastEventAt ? ago(b.repo.lastEventAt) : '–'],
				['Last checked', b.repo?.lastCheckedAt ? ago(b.repo.lastCheckedAt) : '–']
			]}
		/>
						</Card.Root>
					</div>
				</section>
			</Tabs.Content>

			<!-- Benchmark -->
			<Tabs.Content value="benchmark" class="flex flex-col gap-[18px]">
				{#if bench}
					<Card.Root data-reveal>
						<Card.Header>
							<Card.Title>{bench.title ?? 'Benchmark'}</Card.Title>
							{#if bench.verdict}<span class="text-[13px] text-text-2">Verdict: {bench.verdict}</span>{/if}
						</Card.Header>
						<p class="m-0 text-[13px] text-text-2">
							{rigLine || 'Rig not recorded'}{bench.referenceRig ? ' · reference rig' : ' · not the reference rig, so FPS is not directly comparable with other builds'}
						</p>
						<p class="m-0 text-[12px] text-text-3">
							{bench.sample === 'full'
								? `Full frame-time log: ${num(bench.totalFrames)} frames.`
								: bench.sample === 'small'
									? `Small sample: ${num(bench.totalFrames)} frames, too few to judge frame pacing.`
									: 'No frame-time log.'}
							Imported from old bench reports, recorded {date(bench.recordedAt)}.
						</p>
					</Card.Root>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>Frame rate</Card.Title>
							<FpsBars
								target={bench.targetFps ?? 30}
								rows={[
									{ label: 'Average', value: bench.avgFps },
									{ label: 'Median', value: bench.medianFps },
									{ label: '1% low', value: bench.low1Fps },
									{ label: '0.1% low', value: bench.low01Fps },
									{ label: 'Lowest', value: bench.minFps },
									{ label: 'Highest', value: bench.maxFps }
								].filter((r) => r.value !== null)}
							/>
							{#if bench.detail?.performance?.footerLeft || bench.duration}
								<p class="m-0 text-[12px] text-text-3">{[bench.detail?.performance?.footerLeft, bench.duration].filter(Boolean).join(' · ')}</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>Frame times</Card.Title>
							<Facts
								items={[
									['Median frame', bench.medianMs !== null ? `${bench.medianMs} ms` : null],
									['90th percentile', bench.p90Ms !== null ? `${bench.p90Ms} ms` : undefined],
									['95th percentile', bench.p95Ms !== null ? `${bench.p95Ms} ms` : undefined],
									['99th percentile', bench.p99Ms !== null ? `${bench.p99Ms} ms` : undefined],
									['Frames over 50 ms', bench.over50Ms !== null && bench.totalFrames ? `${num(bench.over50Ms)} (${Math.round((bench.over50Ms / bench.totalFrames) * 100)}%)` : null],
									['Frames over 100 ms', bench.over100Ms !== null ? num(bench.over100Ms) : null],
									['Longest frame', bench.longestMs !== null ? `${num(bench.longestMs, 1)} ms` : null],
									['Frames logged', num(bench.totalFrames)]
								]}
							/>
							{#if bench.detail?.frameTimeSubtitle}<p class="m-0 text-[12px] text-text-3">{bench.detail.frameTimeSubtitle}</p>{/if}
						</Card.Root>
					</div>
					{#if memChart}
						{@const vPeak = memPeak('vram')}
						{@const rPeak = memPeak('ram')}
						<Card.Root data-reveal>
							<Card.Header>
								<Card.Title>Memory over the run</Card.Title>
								<span class="text-[13px] text-text-2">
									{[
										vPeak !== null ? `VRAM peak ${vPeak} GB${memChart.budgetGb ? ` of ${memChart.budgetGb} GB` : ''}` : null,
										rPeak !== null ? `RAM peak ${rPeak} GB` : null
									]
										.filter(Boolean)
										.join(' · ')}
								</span>
							</Card.Header>
							<LineChart
								series={memSeries}
								yMin={memTicks[0]}
								yMax={memTicks[memTicks.length - 1]}
								yTicks={memTicks}
								yFormat={(v) => `${v} GB`}
								xFormat={(i) => memChart.points[i]?.label ?? ''}
								height={220}
								ariaLabel="Memory over the run: video memory peak {vPeak ?? 'not measured'} GB, game memory peak {rPeak ?? 'not measured'} GB"
							/>
							{#if memChart.subtitle}<p class="m-0 text-[12px] text-text-3">{memChart.subtitle}</p>{/if}
						</Card.Root>
					{/if}
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>Test settings</Card.Title>
							<Facts
								items={[
									['Console profile', bench.consoleProfile],
									['Graphics card', bench.gpu],
									['Processor', bench.cpu ?? undefined],
									['Memory', bench.ram ?? undefined],
									['Resolution', bench.resolution],
									['Upscaling', bench.upscaling ?? undefined],
									['Frame generation', bench.frameGen],
									['Ray tracing', bench.rayTracing ?? undefined]
								]}
							/>
						</Card.Root>
						{#if bench.note}
							<Card.Root data-reveal>
								<Card.Title>Notes</Card.Title>
								<p class="m-0 text-text-2">{bench.note}</p>
							</Card.Root>
						{/if}
					</div>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Header>
								<Card.Title>Ray tracing</Card.Title>
								{#if rt?.mode}<span class="text-[13px] text-text-2">{rt.mode}</span>{/if}
							</Card.Header>
							{#if rt}
								<Facts
									items={[
										['Average FPS, ray tracing on', rt.onFps !== undefined ? fps(rt.onFps) : null],
										['Average FPS, ray tracing off', rt.offFps !== undefined ? fps(rt.offFps) : null],
										['Cost of ray tracing', rtCost],
										['Median frame, on / off', pair(rt.onMedianMs, rt.offMedianMs, 'ms')],
										['99th percentile, on / off', pair(rt.onP99Ms, rt.offP99Ms, 'ms')],
										['Peak video memory, on / off', pair(rt.onVramMb, rt.offVramMb, 'MB')]
									]}
								/>
								{#if rt.note}<p class="m-0 text-[12px] text-text-3">{rt.note}</p>{/if}
							{:else}
								<p class="m-0 text-[13px] text-text-3">
									No on/off comparison in this run. Ray tracing setting: {bench.rayTracing ?? 'not recorded'}.
								</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>Memory use</Card.Title>
							{#if mem}
								<Facts
									items={[
										['Peak video memory', mb(mem.peakVramMb)],
										['Average video memory', mb(mem.avgVramMb)],
										['Video memory budget', mb(mem.budgetVramMb)],
										['Peak game memory (working set)', mb(mem.peakRamMb)],
										['Average game memory (working set)', mb(mem.avgRamMb)],
										['Peak private memory', mb(mem.privateRamMb)],
										['Peak system commit', mb(mem.commitPeakMb)],
										['Lowest free system memory', mb(mem.minFreeRamMb)]
									]}
								/>
								{#if mem.note}<p class="m-0 text-[12px] text-text-3">{mem.note}</p>{/if}
							{:else}
								<p class="m-0 text-[13px] text-text-3">Not measured in this run.</p>
							{/if}
						</Card.Root>
					</div>
				{:else}
					<EmptyState
						title="No benchmark yet"
						body="This build has no frame-time log, so its performance part uses the tester's reported FPS ({fps(b.metrics?.fps)}) and frame pacing is not measured."
					>
						{#snippet icon()}<GaugeIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{/if}
			</Tabs.Content>

			<!-- History -->
			<Tabs.Content value="history" class="flex flex-col gap-[18px]">
				<Card.Root data-reveal>
					<Card.Header>
						<Card.Title>Score over time</Card.Title>
						<span class="text-[13px] text-text-2">{b.history.length} recorded changes since {date(b.history[0]?.recordedAt)}</span>
					</Card.Header>
					{#if b.history.length > 1}
						<LineChart
							series={historySeries}
							stepped
							xFormat={(t) => new Date(t).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}
							ariaLabel="actiVIty score and old score for {b.name} over time"
						/>
					{:else}
						<p class="m-0 text-text-3">Only one record so far. The chart appears after the first change.</p>
					{/if}
					<p class="m-0 text-[12px] text-text-3">Every change is kept. Nothing is overwritten.</p>
				</Card.Root>
				<Card.Root class="p-2 phone:p-3" data-reveal>
					<Table>
						<thead>
							<tr>
								<th>When</th>
								<th class="num">Score</th>
								<th class="num">Old</th>
								<th>Status</th>
								<th class="num">FPS</th>
								<th class="num">Stability</th>
								<th class="num">Graphics</th>
								<th class="num">Story</th>
								<th>Source</th>
							</tr>
						</thead>
						<tbody>
							{#each [...b.history].reverse() as h (h.id)}
								<tr>
									<td class="whitespace-nowrap">{date(h.recordedAt, true)}</td>
									<td class="num font-semibold">{h.derivedScore ?? '–'}</td>
									<td class="num text-text-2">{h.reportedScore ?? '–'}</td>
									<td class="whitespace-nowrap">{h.status} · {h.verified ? 'Verified' : 'Estimated'}</td>
									<td class="num">{h.fps ?? '–'}</td>
									<td class="num">{h.stability ?? '–'}</td>
									<td class="num">{h.graphics ?? '–'}</td>
									<td class="num">{h.story ?? '–'}</td>
									<td class="text-[12px] text-text-3" title={oldReportsText(h.reason)}>
										{sourceNames[h.source] ?? h.source}{#if h.editor} · {h.editor}{/if}
									</td>
								</tr>
							{/each}
						</tbody>
					</Table>
				</Card.Root>
			</Tabs.Content>

			<!-- Activity -->
			<Tabs.Content value="activity" class="flex flex-col gap-[18px]">
				{#if !b.repoDetail || b.repoDetail.kind === 'untracked'}
					<EmptyState
						title="Source activity can't be tracked"
						body={b.repoDetail?.untrackedReason ?? 'This build has no public source repository, so there are no commits or releases to follow.'}
					>
						{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{:else}
					<div class="grid grid-cols-2 gap-[18px] lg:grid-cols-4">
						{#each [['Stars', b.repo?.stars], ['Forks', b.repo?.forks], ['Changes this week', b.repo?.eventsLast7d], ['Last push', null]] as [label, v] (label)}
							<Card.Root data-reveal>
								<p class="type-eyebrow">{label}</p>
								{#if label === 'Last push'}
									<p class="type-tile-title m-0">{b.repo?.pushedAt ? ago(b.repo.pushedAt) : 'Not seen yet'}</p>
								{:else}
									<p class="type-number m-0 mt-1">{v ?? '–'}</p>
								{/if}
							</Card.Root>
						{/each}
					</div>
					<Card.Root data-reveal>
						<Card.Header>
							<Card.Title>Commits, releases and forks</Card.Title>
							<span class="text-[13px] text-text-2">{b.repoDetail.host}/{b.repoDetail.owner}/{b.repoDetail.name}</span>
						</Card.Header>
						{#if b.repoDetail.unavailableStatus}
							<p class="m-0 text-danger-hi">The repository answered {b.repoDetail.unavailableStatus === 404 ? 'not found' : 'unavailable for legal reasons'} on {date(b.repoDetail.lastCheckedAt, true)}. Its history is kept.</p>
						{/if}
						{#if b.events.length}
							<div class="-mx-2.5 flex flex-col gap-1">
								{#each b.events as e (e.id)}<EventRow event={e} showBuild={false} />{/each}
							</div>
						{:else}
							<p class="m-0 text-text-3">{b.repoDetail.lastOkAt ? 'No commits, releases or forks seen yet.' : 'Waiting for the first sync of this repository.'}</p>
						{/if}
						<p class="m-0 text-[12px] text-text-3">
							Checked {ago(b.repoDetail.lastCheckedAt)}{b.repoDetail.lastError ? `. Last check could not read the repository: ${b.repoDetail.lastError}` : '.'}
						</p>
					</Card.Root>
				{/if}
			</Tabs.Content>

			<!-- Images -->
			<Tabs.Content value="images">
				{#if b.images.length}
					<div class="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-4">
						{#each b.images as img, i (i)}
							<button
								class="group flex flex-col gap-1.5 text-left"
								onclick={() => {
									imageIndex = i;
									imageOpen = true;
								}}
							>
								<img src={img.url} alt={img.caption ?? `${b.name} screenshot ${i + 1}`} loading="lazy" class="aspect-video w-full rounded-md border border-line bg-sunken object-cover transition-colors group-hover:border-line-strong" />
								<span class="line-clamp-2 text-[12px] text-text-3">{img.caption}</span>
							</button>
						{/each}
					</div>
				{:else}
					<EmptyState title="No screenshots" body="actiVIty had no screenshots for this build.">
						{#snippet icon()}<ImageIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{/if}
			</Tabs.Content>
		</Tabs.Root>
</div>

<Dialog.Root bind:open={imageOpen}>
	<Dialog.Content size="wide">
		<Dialog.Header>
			<Dialog.Title>{b.name} · {imageIndex + 1} of {b.images.length}</Dialog.Title>
		</Dialog.Header>
		<div class="flex flex-col gap-3 overflow-auto p-5">
			<img src={b.images[imageIndex]?.url} alt={b.images[imageIndex]?.caption ?? ''} class="max-h-[65vh] w-full rounded-md object-contain" />
			<p class="m-0 text-[13px] text-text-2">{b.images[imageIndex]?.caption}</p>
		</div>
		<Dialog.Footer>
			<Button variant="ghost" disabled={imageIndex === 0} onclick={() => imageIndex--}>Previous</Button>
			<Button variant="secondary" disabled={imageIndex >= b.images.length - 1} onclick={() => imageIndex++}>Next</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
