<script lang="ts">
	import { onMount } from 'svelte';
	import TimerIcon from '@lucide/svelte/icons/timer';
	import { t } from '#lib/i18n/index.svelte.js';

	// Time since the game's EXE was released. Hard-coded; not worked out from scores.
	const EXE_RELEASED = Date.parse('2026-11-23T14:36:00Z');

	let now = $state(Date.now());
	onMount(() => {
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	function parts(ms: number) {
		const s = Math.max(0, Math.floor(ms / 1000));
		return [
			{ v: Math.floor(s / 86400), u: 'since.days' },
			{ v: Math.floor((s % 86400) / 3600), u: 'since.hrs' },
			{ v: Math.floor((s % 3600) / 60), u: 'since.min' },
			{ v: s % 60, u: 'since.sec' }
		];
	}
	const since = $derived(parts(now - EXE_RELEASED));
</script>

<div class="race-item flex flex-col items-center gap-1.5 p-2.5 text-center phone:gap-2 phone:p-4">
	<p class="type-eyebrow m-0 inline-flex items-center gap-1.5 !text-[10px] phone:!text-[12px]"><TimerIcon class="size-3.5" aria-hidden="true" /><span class="phone:hidden">{t('since.short')}</span><span class="hidden phone:inline">{t('since.long')}</span></p>
	<div class="flex gap-1.5 phone:gap-3">
		{#each since as p (p.u)}
			<span class="flex min-w-[26px] flex-col items-center phone:min-w-[44px]">
				<span class="type-heading text-[18px] tabular-nums phone:text-[26px]">{String(p.v).padStart(2, '0')}</span>
				<span class="text-[9.5px] text-text-3 phone:text-[11px]">{t(p.u)}</span>
			</span>
		{/each}
	</div>
	<p class="m-0 text-[10.5px] text-text-3 phone:text-[12px]">23 Nov 2026, 14:36 UTC</p>
</div>

