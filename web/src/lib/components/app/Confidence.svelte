<script lang="ts">
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { confidenceLabel } from '#lib/format.js';
	import type { Score } from '#lib/api.js';

	// Confidence in words, never a coloured dot (R-070).
	let { score }: { score: Score | null } = $props();
	const tip = $derived(
		score
			? `${Math.round(score.coverage * 100)}% of the score's weight is measured. ${score.parts.filter((p) => p.value === null).map((p) => p.label).join(', ') || 'Nothing'} not measured.`
			: 'No score.'
	);
</script>

<Tooltip.Root>
	<Tooltip.Trigger class="w-fit cursor-help text-left text-[12px] text-text-3 underline decoration-line-strong decoration-dotted underline-offset-4">
		{score ? confidenceLabel(score.confidence) : 'No score'}
	</Tooltip.Trigger>
	<Tooltip.Content>{tip}</Tooltip.Content>
</Tooltip.Root>
