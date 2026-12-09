<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import CompassIcon from '@lucide/svelte/icons/compass';
	import { t } from '#lib/i18n/index.svelte.js';
</script>

<div class="mx-auto max-w-[640px] p-4 phone:p-7">
	<EmptyState
		title={t(page.status === 404 ? 'error.notFound' : 'error.couldNotLoad')}
		body={page.error?.message ?? t('error.body')}
	>
		{#snippet icon()}<CompassIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
		{#snippet action()}<Button href="/">{t('error.goHome')}</Button>{/snippet}
	</EmptyState>
</div>
