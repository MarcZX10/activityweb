<script lang="ts">
	import { coverClass } from '#lib/ncf-mesh/mesh.js';
	import { initials } from '#lib/format.js';

	let { id, name, class: className = '' }: { id: string; name: string; class?: string } = $props();
</script>

<span class="{coverClass(id)} {className}" aria-hidden="true"><span>{initials(name)}</span></span>
