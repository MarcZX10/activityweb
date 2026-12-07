<script lang="ts" module>
	let n = 0;
</script>

<script lang="ts">
	// AV monogram: a crossbar-less Λ and a V built from bold slanted strokes and upright stems, filled with the sunrise gradient.
	let { class: className = '' }: { class?: string } = $props();
	const id = `av-grad-${n++}`;
</script>

<svg viewBox="0 0 120 50" class="h-[16px] w-auto shrink-0 -translate-y-px {className}" aria-hidden="true" focusable="false">
	<defs>
		<linearGradient {id} x1="0" y1="0" x2="120" y2="0" gradientUnits="userSpaceOnUse">
			<stop offset="0" stop-color="var(--mesh-3)" />
			<stop offset="0.35" stop-color="var(--mesh-2)" />
			<stop offset="0.7" stop-color="var(--mesh-4)" />
			<stop offset="1" stop-color="var(--mesh-1)" />
		</linearGradient>
	</defs>
	<g fill="url(#{id})">
		<!-- Λ: a slanted stroke leaning into an upright stem, flat ends -->
		<path d="M0 50 L44 0 L56 0 L56 50 L44 50 L44 18.2 L16 50 Z" />
		<!-- V: an upright stem kicking out into a slanted stroke -->
		<path d="M64 0 L76 0 L76 31.8 L104 0 L120 0 L76 50 L64 50 Z" />
	</g>
</svg>
