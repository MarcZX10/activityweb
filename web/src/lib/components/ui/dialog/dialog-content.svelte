<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import XIcon from '@lucide/svelte/icons/x';
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/utils.js';
	import Overlay from './dialog-overlay.svelte';

	let {
		ref = $bindable(null),
		class: className,
		size = 'default',
		showClose = true,
		children,
		...restProps
	}: DialogPrimitive.ContentProps & { size?: 'default' | 'sm' | 'wide'; showClose?: boolean; children?: Snippet } = $props();

	const widths = { sm: 'w-[min(420px,calc(100vw-32px))]', default: 'w-[min(680px,calc(100vw-32px))]', wide: 'w-[min(1040px,calc(100vw-32px))]' };
</script>

<DialogPrimitive.Portal>
	<Overlay />
	<DialogPrimitive.Content
		bind:ref
		data-slot="dialog-content"
		class={cn(
			'fixed left-1/2 top-1/2 z-50 flex max-h-[calc(100dvh-32px)] phone:max-h-[calc(100dvh-48px)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-xl border border-line-strong bg-menu-bg text-text shadow-ncf-lift outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-[0.97] data-[state=open]:duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:duration-150',
			widths[size],
			className
		)}
		{...restProps}
	>
		{@render children?.()}
		{#if showClose}
			<DialogPrimitive.Close
				class="absolute right-3 top-3 inline-flex size-8 items-center justify-center rounded-sm text-text-2 transition-colors hover:bg-hover hover:text-text"
				aria-label={t('common.close')}
			>
				<XIcon class="size-4" strokeWidth={1.8} />
			</DialogPrimitive.Close>
		{/if}
	</DialogPrimitive.Content>
</DialogPrimitive.Portal>
