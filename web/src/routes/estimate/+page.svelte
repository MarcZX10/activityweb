<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { estimate, type Model } from '#lib/estimator.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const m = $derived(data.model as Model | null);
	const builds = $derived((data.overview?.builds ?? []).filter((b) => m?.buildBaselines[b.id]));

	let buildId = $state('');
	let gpuId = $state('rtx4060');
	let cpuId = $state('');
	let ram = $state('32');
	let rt = $state('off');
	let vram = $state<number | null>(null);

	$effect(() => {
		if (!buildId && builds[0]) buildId = builds[0].id;
		if (!cpuId && m) cpuId = m.cpus.find((c) => c.id === '7600x')?.id ?? m.cpus[Math.floor(m.cpus.length / 2)].id;
	});

	const gpu = $derived(m?.gpus.find((g) => g.id === gpuId));
	const cpu = $derived(m?.cpus.find((c) => c.id === cpuId));
	const vramGb = $derived(vram ?? gpu?.defaultVram ?? 8);
	const est = $derived(m && gpu && cpu && buildId ? estimate(m, buildId, gpu, cpu, Number(ram), vramGb, rt === 'on') : null);
	const build = $derived(builds.find((b) => b.id === buildId));
	const cpuGroups = $derived([...new Set(m?.cpus.map((c) => c.group) ?? [])]);
</script>

<svelte:head><title>Estimate · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow="actiVIty / estimate" title="Will it run on my PC?">
		A rough projection from each build's benchmark, scaled by your hardware. It is a formula, not a test, so it gives a range. Where testers have run the build on your exact card, that number is shown instead.
	</PageHeader>

	{#if data.error || !m}
		<p class="m-0 text-center text-danger-hi">{data.error ?? 'Could not load the estimator.'}</p>
	{:else}
		<div class="mx-auto grid w-full max-w-[1000px] grid-cols-1 gap-[18px] lg:grid-cols-[340px_minmax(0,1fr)]">
			<Card.Root class="self-start" data-reveal>
				<Card.Title>Your setup</Card.Title>
				<label class="flex flex-col gap-1.5">
					<span class="text-[13px] font-semibold text-text-2">Build</span>
					<Select.Root type="single" bind:value={buildId}>
						<Select.Trigger><span>{build?.name ?? 'Pick a build'}</span></Select.Trigger>
						<Select.Content>
							{#each builds as b (b.id)}<Select.Item value={b.id} label={b.name} />{/each}
						</Select.Content>
					</Select.Root>
					<span class="text-[12px] text-text-3">Only builds with a benchmark baseline can be projected.</span>
				</label>
				<label class="flex flex-col gap-1.5">
					<span class="text-[13px] font-semibold text-text-2">Graphics card</span>
					<Select.Root type="single" bind:value={gpuId} onValueChange={() => (vram = null)}>
						<Select.Trigger><span>{gpu?.name}</span></Select.Trigger>
						<Select.Content>
							{#each m.gpus as g (g.id)}<Select.Item value={g.id} label={g.name} />{/each}
						</Select.Content>
					</Select.Root>
				</label>
				<label class="flex flex-col gap-1.5">
					<span class="text-[13px] font-semibold text-text-2">Processor</span>
					<Select.Root type="single" bind:value={cpuId}>
						<Select.Trigger><span>{cpu?.name}</span></Select.Trigger>
						<Select.Content>
							{#each cpuGroups as grp (grp)}
								{#each m.cpus.filter((c) => c.group === grp) as c (c.id)}<Select.Item value={c.id} label={c.name} />{/each}
							{/each}
						</Select.Content>
					</Select.Root>
				</label>
				<div class="flex flex-col gap-1.5">
					<span class="text-[13px] font-semibold text-text-2">System memory</span>
					<Tabs.Root bind:value={ram}>
						<Tabs.List class="flex w-full">
							{#each ['8', '16', '32', '64'] as r (r)}<Tabs.Trigger value={r} class="flex-1">{r} GB</Tabs.Trigger>{/each}
						</Tabs.List>
					</Tabs.Root>
				</div>
				<div class="flex flex-col gap-1.5">
					<span class="text-[13px] font-semibold text-text-2">Ray tracing</span>
					<Tabs.Root bind:value={rt}>
						<Tabs.List class="flex w-full">
							<Tabs.Trigger value="off" class="flex-1">Off</Tabs.Trigger>
							<Tabs.Trigger value="on" class="flex-1">On</Tabs.Trigger>
						</Tabs.List>
					</Tabs.Root>
				</div>
				<p class="m-0 text-[12px] text-text-3">Video memory: {vramGb} GB, the usual amount for this card.</p>
			</Card.Root>

			{#if est && build}
				<div class="flex min-w-0 flex-col gap-[18px]">
					<Card.Root data-reveal>
						<p class="type-eyebrow">{est.kind === 'measured' ? 'Measured by testers on this card' : 'Rough projection'}</p>
						{#if est.measuredFps !== null}
							<p class="type-number m-0 mt-1">{est.measuredFps} FPS</p>
							<p class="m-0 text-text-2">Median frame rate reported for {build.name} on a {gpu?.name}, ray tracing off. Imported from old bench reports.</p>
							<p class="m-0 text-[13px] text-text-3">The formula below would have guessed {est.low}–{est.high} FPS.</p>
						{:else}
							<p class="type-number m-0 mt-1">{est.low}–{est.high} FPS</p>
							<p class="m-0 text-text-2">
								Likely average for {build.name}, with 1% lows near {est.onePercent} FPS. Nobody has tested this exact setup, so treat it as a guide.
							</p>
						{/if}
						<div class="mesh-bar mt-2" role="progressbar" aria-label="Against a 30 FPS target" aria-valuemin={0} aria-valuemax={30} aria-valuenow={Math.min(30, est.measuredFps ?? est.avg)}>
							<span style:width="{Math.min(100, ((est.measuredFps ?? est.avg) / 30) * 100)}%"></span>
						</div>
						<p class="m-0 text-[12px] text-text-3">Bar shows the middle figure against a 30 FPS target.</p>
					</Card.Root>
					<Card.Root data-reveal>
						<Card.Title>What moves the number</Card.Title>
						<div class="flex flex-col">
							{#each est.factors as f (f.label)}
								<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 border-b border-line py-2.5 last:border-0">
									<span class="text-[14px] font-semibold">{f.label}</span>
									<span class="text-right text-[14px] font-semibold tabular-nums">×{f.value.toFixed(2)}</span>
									<span class="col-span-2 text-[12px] text-text-3">{f.why}</span>
								</div>
							{/each}
						</div>
						<p class="m-0 text-[12px] text-text-3">
							Starts from the build's benchmark average and multiplies by each factor. Figures above 26 FPS are pulled down because no build has held more than about 35 FPS. The range is ±25%.
						</p>
					</Card.Root>
				</div>
			{/if}
		</div>
	{/if}
</div>
