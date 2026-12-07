<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import CompassIcon from '@lucide/svelte/icons/compass';
</script>

<div class="mx-auto max-w-[640px] p-4 phone:p-7">
	<EmptyState
		title={page.status === 404 ? 'Page not found' : 'Could not load this page'}
		body={page.error?.message ?? 'Something went wrong. Reload to try again.'}
	>
		{#snippet icon()}<CompassIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
		{#snippet action()}<Button href="/">Go to the overview</Button>{/snippet}
	</EmptyState>
</div>
