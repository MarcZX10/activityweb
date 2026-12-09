<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	let { items }: { items: [string, string | number | null | undefined][] } = $props();
</script>

<dl class="m-0 flex flex-col">
	{#each items.filter(([, v]) => v !== undefined) as [k, v] (k)}
		<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-4 border-b border-line py-2 last:border-0">
			<dt class="text-[13px] text-text-3">{k}</dt>
			<dd class="m-0 text-right text-[13px] font-medium text-text tabular-nums">{v ?? t('common.notMeasured')}</dd>
		</div>
	{/each}
</dl>
