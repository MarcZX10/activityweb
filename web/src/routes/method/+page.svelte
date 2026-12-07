<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { reveal } from '#lib/components/app/motion.js';
	import { num } from '#lib/format.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const m = $derived(data.method);
	const o = $derived(data.overview);
	const disagreements = $derived(
		(o?.builds ?? [])
			.filter((b) => b.score?.value !== null && b.score?.value !== undefined && b.reportedScore !== null)
			.map((b) => ({ b, diff: (b.score!.value ?? 0) - (b.reportedScore ?? 0) }))
			.sort((x, y) => Math.abs(y.diff) - Math.abs(x.diff))
			.slice(0, 5)
	);
</script>

<svelte:head><title>How scoring works · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<div class="mx-auto flex w-full max-w-[880px] flex-col gap-[18px]">
		<PageHeader eyebrow="actiVIty / method" title="How scoring works">
			BuildWatch typed one score by hand for each build. actiVIty works it out from parts, says where each part came from, and leaves out what nobody measured instead of guessing.
		</PageHeader>
	</div>

	{#if !m}
		<p class="m-0 text-center text-danger-hi">{data.error}</p>
	{:else}
		<!-- The five parts: feature columns -->
		<section class="flex flex-col gap-[18px]" aria-labelledby="parts-heading">
			{@render sectionHead('parts-heading', 'The five parts', 'Each build is scored on five things. The share of the score each one carries is fixed and published.')}
			<div class="grid grid-cols-1 gap-[18px] sm:grid-cols-2 lg:grid-cols-5">
				{#each m.weights as w (w.key)}
					<Card.Root data-reveal>
						<p class="type-eyebrow">{w.label}</p>
						<p class="type-number m-0 mt-1">{Math.round(w.weight * 100)}%</p>
						<div class="mesh-bar" role="progressbar" aria-label="{w.label} weight" aria-valuemin={0} aria-valuemax={100} aria-valuenow={w.weight * 100}>
							<span style:width="{w.weight * 100}%"></span>
						</div>
						<p class="m-0 text-[13px] text-text-2">{w.how}</p>
					</Card.Root>
				{/each}
			</div>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="together-heading">
			{@render sectionHead('together-heading', 'Putting it together', 'A weighted average of what was measured, and nothing else.')}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-2">
				<Card.Root data-reveal>
					<Card.Title>Only what was measured</Card.Title>
					<p class="m-0 text-text-2">
						The score is the weighted average of the parts that were measured. If a build has no frame-time log, frame pacing is left out and the other four parts share its weight.
					</p>
					<p class="m-0 text-text-2">
						If less than {Math.round(m.minimumCoverage * 100)}% of the weight is measured, the build gets no score at all rather than a number built on one or two guesses.
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>Every part is labelled</Card.Title>
					<Facts
						items={[
							['Measured', 'Read from a benchmark log'],
							['Tester rating', "A tester's judgement, 0 to 100"],
							['Reported', 'Stated by the tester or developer'],
							['Not measured', 'Left out of the score']
						]}
					/>
				</Card.Root>
			</div>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="confidence-heading">
			{@render sectionHead('confidence-heading', 'Confidence', 'How much of a score rests on logs rather than judgement.')}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-3">
				{#each [['High', m.confidence.high], ['Medium', m.confidence.medium], ['Low', m.confidence.low]] as [label, text] (label)}
					<Card.Root data-reveal>
						<p class="type-tile-title m-0">{label}</p>
						<p class="m-0 text-[13px] text-text-2">{text}</p>
					</Card.Root>
				{/each}
			</div>
			<p class="m-0 text-center text-[13px] text-text-2" data-reveal>
				Frame pacing needs at least {num(m.minFramesForPacing)} logged frames. FPS from any card other than the {m.referenceGpu} reference rig is marked, because a faster card makes a build look better than it is.
			</p>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="disagree-heading">
			{@render sectionHead('disagree-heading', 'Where we disagree with BuildWatch most', 'The same inputs, scored by the published weights instead of by hand.')}
			<Card.Root data-reveal>
				<Facts
					items={disagreements.map(({ b, diff }) => [
						b.name,
						`${b.score?.value} here · ${b.reportedScore} on BuildWatch · ${diff > 0 ? '+' : '−'}${Math.abs(diff)}`
					])}
				/>
			</Card.Root>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="sources-heading">
			{@render sectionHead('sources-heading', 'Where the data comes from', 'Imported history, then live sources.')}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-2">
				<Card.Root data-reveal>
					<Card.Title>Builds and history</Card.Title>
					<p class="m-0 text-text-2">
						Builds, ratings, benchmarks and the full score history were imported from BuildWatch VI
						(<a class="font-semibold text-signal-hi hover:underline" href={m.importedFrom.repo} target="_blank" rel="noopener noreferrer">Traizeryt/websiteport</a>
						at commit {m.importedFrom.commit.slice(0, 7)}), rebuilt from every commit that changed a score. New changes are recorded here with who made them and why.
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>Repo activity</Card.Title>
					<p class="m-0 text-text-2">
						Commits, releases, tags and forks come straight from the GitHub and Gitea APIs. They are shown, never scored.
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>Test rigs</Card.Title>
					<Facts items={[['Main rig', m.testRigs.primary], ['Low-end rig', m.testRigs.lowEnd]]} />
					<p class="m-0 text-[12px] text-text-3">As stated by BuildWatch. Several benchmarks were run on other cards; each says which.</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>What we dropped</Card.Title>
					<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
						<li>The release-date countdown and the "playable by" prediction. Nobody can know that date.</li>
						<li>The "AI analysis" steps in the estimator. It was always a fixed formula; it now says so and shows its factors.</li>
						<li>Silent score edits. Every change is kept and shown in each build's history.</li>
					</ul>
				</Card.Root>
			</div>
		</section>

		<!-- Closing call to action -->
		<section class="mx-auto mt-12 flex w-full max-w-[880px] flex-col items-center gap-4 rounded-lg border border-line bg-panel px-6 py-12 text-center" data-reveal>
			<h2 class="type-title m-0 text-[30px]">See every score, worked out.</h2>
			<p class="m-0 max-w-[52ch] text-[15px] text-text-2">Open any build to see its parts, its benchmark and every change since it was first recorded.</p>
			<Button href="/builds" size="lg">See every build</Button>
		</section>
	{/if}
</div>

{#snippet sectionHead(id: string, title: string, intro: string)}
	<div class="mx-auto flex max-w-[640px] flex-col items-center gap-2 text-center" data-reveal>
		<h2 {id} class="type-title m-0 text-[28px]">{title}</h2>
		<p class="m-0 text-[15px] text-text-2">{intro}</p>
	</div>
{/snippet}
