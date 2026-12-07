<script lang="ts">
	import { progressColor } from '#lib/format.js';
	let { value, label = 'Score', class: className = '' }: { value: number | null; label?: string; class?: string } = $props();
</script>

<div
	class="mesh-bar {className}"
	role="progressbar"
	aria-label={label}
	aria-valuemin={0}
	aria-valuemax={100}
	aria-valuenow={value ?? undefined}
	aria-valuetext={value === null ? 'Not measured' : `${value} of 100`}
>
	<span style:width="{value ?? 0}%" style:background={progressColor(value)}></span>
</div>
