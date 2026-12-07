<script lang="ts">
	import { coverClass } from '#lib/ncf-mesh/mesh.js';
	import { initials } from '#lib/format.js';

	let {
		id,
		name,
		icons = [],
		class: className = ''
	}: { id: string; name: string; icons?: string[]; class?: string } = $props();

	// Try each icon in turn; fall back to the letter tile when none load.
	let failed = $state(0);
	const src = $derived(icons[failed]);
</script>

{#if src}
	<span class="mesh-cover {className.includes("!h-") ? "" : "!h-10 !w-10"} overflow-hidden border border-line bg-panel-2 {className}" aria-hidden="true">
		<img {src} alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" class="h-full w-full object-cover" onerror={() => failed++} />
	</span>
{:else}
	<span class="{coverClass(id)} {className.includes("!h-") ? "" : "!h-10 !w-10"} {className}" aria-hidden="true"><span>{initials(name)}</span></span>
{/if}
