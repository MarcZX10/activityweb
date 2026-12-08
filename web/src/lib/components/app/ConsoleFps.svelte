<script lang="ts">
	import type { ConsoleFps } from '#lib/api.js';

	// Average FPS per console profile under a build's name. Another tester's number (measured on their own PC)
	// gets a dashed border; the note says where each number comes from.
	let { list }: { list: ConsoleFps[] | null } = $props();
	const order = { 'series-s': 0, 'series-x': 1 } as const;
	const label = { 'series-s': 'Series S', 'series-x': 'Series X' } as const;
	const items = $derived([...(list ?? [])].sort((a, b) => order[a.console] - order[b.console]));
</script>

{#if items.length}
	<span class="relative z-10 flex w-fit flex-wrap gap-1.5 pt-1">
		{#each items as c (c.console)}
			<span
				class="inline-flex h-6 items-center gap-1 whitespace-nowrap rounded-sm border bg-panel px-2 text-[12px] text-text-3 {c.ours ? 'border-line-strong' : 'border-dashed border-line-strong'}"
				title={c.note ?? (c.ours ? 'Our bench' : "Another tester's benchmark on their PC")}
			>
				{label[c.console]} ·
				<span class="font-semibold tabular-nums {c.console === 'series-s' ? 'text-chart-1' : 'text-chart-2'}">{c.fps.toFixed(1)} FPS</span>
			</span>
		{/each}
	</span>
{/if}
