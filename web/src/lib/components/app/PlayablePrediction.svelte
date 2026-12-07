<script lang="ts">
	import { onMount } from 'svelte';
	import TimerIcon from '@lucide/svelte/icons/timer';
	import FlagIcon from '@lucide/svelte/icons/flag';

	// Carried over from BuildWatch as-is. The ETA is their prediction, not something computed from scores.
	const EXE_RELEASED = Date.parse('2026-11-23T14:36:00Z');
	const ETA = new Date(2026, 11, 9, 0, 0, 0).getTime(); // 9 Dec 2026, visitor's local midnight
	const ETA_LABEL = 'Dec 9–10, 2026';

	let now = $state(Date.now());
	onMount(() => {
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	function parts(ms: number) {
		const s = Math.max(0, Math.floor(ms / 1000));
		return [
			{ v: Math.floor(s / 86400), u: 'days' },
			{ v: Math.floor((s % 86400) / 3600), u: 'hrs' },
			{ v: Math.floor((s % 3600) / 60), u: 'min' },
			{ v: s % 60, u: 'sec' }
		];
	}
	const since = $derived(parts(now - EXE_RELEASED));
	const until = $derived(parts(ETA - now));
	const reached = $derived(now >= ETA);
</script>

<div class="grid grid-cols-1 gap-[14px] md:grid-cols-2">
	<div class="race-item flex flex-col items-center gap-2 p-4 text-center">
		<p class="type-eyebrow m-0 inline-flex items-center gap-1.5"><TimerIcon class="size-3.5" aria-hidden="true" />Since the EXE was released</p>
		<div class="flex gap-3">
			{#each since as p (p.u)}
				<span class="flex min-w-[44px] flex-col items-center">
					<span class="type-heading text-[26px] tabular-nums">{String(p.v).padStart(2, '0')}</span>
					<span class="text-[11px] text-text-3">{p.u}</span>
				</span>
			{/each}
		</div>
		<p class="m-0 text-[12px] text-text-3">23 Nov 2026, 14:36 UTC</p>
	</div>
	<div class="race-item flex flex-col items-center gap-2 p-4 text-center">
		<p class="type-eyebrow m-0 inline-flex items-center gap-1.5"><FlagIcon class="size-3.5" aria-hidden="true" />Playable build prediction</p>
		{#if reached}
			<span class="type-heading text-[26px]">Window reached</span>
		{:else}
			<div class="flex gap-3">
				{#each until as p (p.u)}
					<span class="flex min-w-[44px] flex-col items-center">
						<span class="type-heading text-[26px] tabular-nums">{String(p.v).padStart(2, '0')}</span>
						<span class="text-[11px] text-text-3">{p.u}</span>
					</span>
				{/each}
			</div>
		{/if}
		<p class="m-0 text-[12px] text-text-3"><b class="font-semibold text-text-2">{ETA_LABEL}</b> · BuildWatch's prediction, not worked out from scores</p>
	</div>
</div>
