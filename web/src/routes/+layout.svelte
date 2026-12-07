<script lang="ts">
	import '../app.css';
	import favicon from '#lib/assets/favicon.svg';
	import fontUrl from '#lib/ncf-mesh/fonts/mona-sans-vf.woff2?url';
	import { ModeWatcher } from 'mode-watcher';
	import { invalidate } from '$app/navigation';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import AppShell from '#lib/components/app/AppShell.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	// Live refresh: values swap in place, no animation, no pulsing (knowledge/18).
	$effect(() => {
		const t = setInterval(() => invalidate('app:overview'), 60_000);
		return () => clearInterval(t);
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<link rel="preload" href={fontUrl} as="font" type="font/woff2" crossorigin="anonymous" />
</svelte:head>

<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />
<Tooltip.Provider delayDuration={300}>
	<AppShell overview={data.overview}>
		{@render children()}
	</AppShell>
</Tooltip.Provider>
<Toaster />
