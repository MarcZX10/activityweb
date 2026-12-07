<script lang="ts" module>
	let n = 0;
</script>

<script lang="ts">
	// AV monogram: an open Λ and a V drawn as thin interlocking triangles, stroked with the sunrise gradient.
	let { class: className = '' }: { class?: string } = $props();
	const id = `av-grad-${n++}`;
</script>

<svg viewBox="0 0 34 24" class="h-[26px] w-auto shrink-0 {className}" aria-hidden="true" focusable="false">
	<defs>
		<linearGradient {id} x1="0" y1="0" x2="34" y2="0" gradientUnits="userSpaceOnUse">
			<stop offset="0" stop-color="var(--mesh-3)" />
			<stop offset="0.35" stop-color="var(--mesh-2)" />
			<stop offset="0.7" stop-color="var(--mesh-4)" />
			<stop offset="1" stop-color="var(--mesh-1)" />
		</linearGradient>
	</defs>
	<g fill="none" stroke="url(#{id})" stroke-width="2.8" stroke-linejoin="miter" stroke-linecap="butt">
		<path d="M2 22 L10.5 2 L19 22" />
		<path d="M15 2 L23.5 22 L32 2" />
	</g>
</svg>
