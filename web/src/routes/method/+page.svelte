<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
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

<div use:reveal class="flex max-w-[960px] flex-col gap-[18px] p-4 phone:p-7">
	<PageHeader eyebrow="actiVIty / method" title="How scoring works">
		BuildWatch typed one score by hand for each build. actiVIty works it out from parts, says where each part came from, and leaves out what nobody measured instead of guessing.
	</PageHeader>

	{#if !m}
		<p class="m-0 text-danger-hi">{data.error}</p>
	{:else}
		<Card.Root data-reveal>
			<Card.Title>The five parts</Card.Title>
			<div class="flex flex-col">
				{#each m.weights as w (w.key)}
					<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 gap-y-1.5 border-b border-line py-3 last:border-0">
						<span class="text-[14px] font-semibold">{w.label}</span>
						<span class="text-right text-[14px] font-semibold tabular-nums">{Math.round(w.weight * 100)}%</span>
						<div class="col-span-2 mesh-bar" role="progressbar" aria-label="{w.label} weight" aria-valuemin={0} aria-valuemax={100} aria-valuenow={w.weight * 100}>
							<span style:width="{w.weight * 100 * 2.5}%"></span>
						</div>
						<span class="col-span-2 text-[13px] text-text-2">{w.how}</span>
					</div>
				{/each}
			</div>
		</Card.Root>

		<div class="grid grid-cols-1 gap-[18px] lg:grid-cols-2">
			<Card.Root data-reveal>
				<Card.Title>Putting it together</Card.Title>
				<p class="m-0 text-text-2">
					The score is the weighted average of the parts that were measured. If a build has no frame-time log, frame pacing is left out and the other four parts share its weight.
				</p>
				<p class="m-0 text-text-2">
					If less than {Math.round(m.minimumCoverage * 100)}% of the weight is measured, the build gets no score at all rather than a number built on one or two guesses.
				</p>
				<p class="m-0 text-text-2">Every part is labelled as one of:</p>
				<Facts
					items={[
						['Measured', 'Read from a benchmark log'],
						['Tester rating', "A tester's judgement, 0 to 100"],
						['Reported', 'Stated by the tester or developer'],
						['Not measured', 'Left out of the score']
					]}
				/>
			</Card.Root>
			<Card.Root data-reveal>
				<Card.Title>Confidence</Card.Title>
				<Facts items={[['High', m.confidence.high], ['Medium', m.confidence.medium], ['Low', m.confidence.low]]} />
				<p class="m-0 text-[13px] text-text-2">
					Frame pacing needs at least {num(m.minFramesForPacing)} logged frames. FPS from any card other than the {m.referenceGpu} reference rig is marked, because a faster card makes a build look better than it is.
				</p>
			</Card.Root>
		</div>

		<Card.Root data-reveal>
			<Card.Title>Where we disagree with BuildWatch most</Card.Title>
			<p class="m-0 text-[13px] text-text-2">The same inputs, scored by the published weights instead of by hand.</p>
			<Facts
				items={disagreements.map(({ b, diff }) => [
					b.name,
					`${b.score?.value} here · ${b.reportedScore} on BuildWatch · ${diff > 0 ? '+' : '−'}${Math.abs(diff)}`
				])}
			/>
		</Card.Root>

		<div class="grid grid-cols-1 gap-[18px] lg:grid-cols-2">
			<Card.Root data-reveal>
				<Card.Title>Test rigs</Card.Title>
				<Facts items={[['Main rig', m.testRigs.primary], ['Low-end rig', m.testRigs.lowEnd]]} />
				<p class="m-0 text-[12px] text-text-3">As stated by BuildWatch. Several benchmarks were run on other cards; each says which.</p>
			</Card.Root>
			<Card.Root data-reveal>
				<Card.Title>Where the data comes from</Card.Title>
				<p class="m-0 text-text-2">
					Builds, ratings, benchmarks and the full score history were imported from BuildWatch VI
					(<a class="font-semibold text-signal-hi hover:underline" href={m.importedFrom.repo} target="_blank" rel="noopener noreferrer">Traizeryt/websiteport</a>
					at commit {m.importedFrom.commit.slice(0, 7)}), rebuilt from every commit that changed a score. New changes are recorded here with who made them and why.
				</p>
				<p class="m-0 text-text-2">
					Commits, releases, tags and forks come straight from the GitHub and Gitea APIs. They are shown, never scored.
				</p>
			</Card.Root>
		</div>

		<Card.Root data-reveal>
			<Card.Title>What we dropped</Card.Title>
			<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
				<li>The release-date countdown and the "playable by" prediction. Nobody can know that date.</li>
				<li>The "AI analysis" steps in the estimator. It was always a fixed formula; it now says so and shows its factors.</li>
				<li>Silent score edits. Every change is kept and shown in each build's history.</li>
			</ul>
		</Card.Root>
	{/if}
</div>
