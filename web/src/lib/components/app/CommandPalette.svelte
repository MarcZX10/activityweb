<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import { navigate } from '#lib/nav.js';
	import { setMode } from 'mode-watcher';
	import SunIcon from '@lucide/svelte/icons/sun';
	import MoonIcon from '@lucide/svelte/icons/moon';
	import MonitorIcon from '@lucide/svelte/icons/monitor';
	import type { BuildSummary } from '#lib/api.js';
	import { buildIcons } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import { allPages } from './nav';
	import LanguagesIcon from '@lucide/svelte/icons/languages';
	import { i18n, t, available } from '#lib/i18n/index.svelte.js';

	let { open = $bindable(false), builds }: { open: boolean; builds: BuildSummary[] } = $props();

	function go(href: string) {
		open = false;
		navigate(href);
	}

	function onKey(e: KeyboardEvent) {
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			open = !open;
		}
	}
</script>

<svelte:window onkeydown={onKey} />

<Dialog.Root bind:open>
	<Dialog.Content showClose={false} class="top-[18%] w-[min(620px,calc(100vw-32px))] translate-y-0" aria-label={t('palette.title')}>
		<Dialog.Title class="sr-only">{t('palette.title')}</Dialog.Title>
		<Command.Root>
			<Command.Input placeholder={t('palette.placeholder')} />
			<Command.List>
				<Command.Empty>{t('common.nothingMatches')}</Command.Empty>
				<Command.Group heading={t('palette.builds')}>
					{#each builds as b (b.id)}
						<Command.Item value="{b.name} {b.author}" onSelect={() => go(`/builds/${b.id}`)}>
							<Cover id={b.id} name={b.name} icons={buildIcons(b)} class="!h-6 !w-6 !rounded-[6px] !text-[11px]" />
							<span class="flex-1 truncate">{b.name}</span>
							<span class="text-[12px] text-text-3">{b.score?.value ?? '–'}</span>
						</Command.Item>
					{/each}
				</Command.Group>
				<Command.Group heading={t('palette.pages')}>
					{#each allPages as n (n.href)}
						<Command.Item value={t('palette.open', { name: t(n.key) })} onSelect={() => go(n.href)}>
							<n.icon strokeWidth={1.8} />
							{t(n.key)}
						</Command.Item>
					{/each}
				</Command.Group>
				<Command.Group heading={t('palette.appearance')}>
					<Command.Item value={t('palette.switchToLight')} onSelect={() => { setMode('light'); open = false; }}><SunIcon strokeWidth={1.8} />{t('palette.switchToLight')}</Command.Item>
					<Command.Item value={t('palette.switchToDark')} onSelect={() => { setMode('dark'); open = false; }}><MoonIcon strokeWidth={1.8} />{t('palette.switchToDark')}</Command.Item>
					<Command.Item value={t('palette.followSystem')} onSelect={() => { setMode('system'); open = false; }}><MonitorIcon strokeWidth={1.8} />{t('palette.followSystem')}</Command.Item>
				</Command.Group>
				{#if available.length > 1}
					<Command.Group heading={t('palette.language')}>
						{#each available as l (l.code)}
							<Command.Item value="{t('palette.language')} {l.name} {l.code}" onSelect={() => { i18n.set(l.code); open = false; }}>
								<LanguagesIcon strokeWidth={1.8} /><span lang={l.code}>{l.name}</span>
							</Command.Item>
						{/each}
					</Command.Group>
				{/if}
			</Command.List>
			<div class="flex gap-4 border-t border-line px-4 py-2.5 text-[12px] text-text-3">
				<span><kbd>↑</kbd> <kbd>↓</kbd> {t('palette.move')}</span>
				<span><kbd>Enter</kbd> {t('palette.enter')}</span>
				<span><kbd>Esc</kbd> {t('palette.esc')}</span>
			</div>
		</Command.Root>
	</Dialog.Content>
</Dialog.Root>
