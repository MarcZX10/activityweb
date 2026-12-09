<script lang="ts">
	import { progressColor } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	let { value, label, class: className = '' }: { value: number | null; label?: string; class?: string } = $props();
</script>

<div
	class="mesh-bar {className}"
	role="progressbar"
	aria-label={label ?? t('score.barLabel')}
	aria-valuemin={0}
	aria-valuemax={100}
	aria-valuenow={value ?? undefined}
	aria-valuetext={value === null ? t('common.notMeasured') : t('score.barValue', { value })}
>
	<span style:width="{value ?? 0}%" style:background={progressColor(value)}></span>
</div>
