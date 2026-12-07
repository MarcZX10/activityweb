<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import { navigate } from '#lib/nav.js';
	import { setMode } from 'mode-watcher';
	import SunIcon from '@lucide/svelte/icons/sun';
	import MoonIcon from '@lucide/svelte/icons/moon';
	import MonitorIcon from '@lucide/svelte/icons/monitor';
	import type { BuildSummary } from '#lib/api.js';
	import { coverClass } from '#lib/ncf-mesh/mesh.js';
	import { initials } from '#lib/format.js';
	import { nav, settingsNav } from './nav';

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
	<Dialog.Content showClose={false} class="top-[18%] w-[min(620px,calc(100vw-32px))] translate-y-0" aria-label="Search or jump to">
		<Dialog.Title class="sr-only">Search or jump to</Dialog.Title>
		<Command.Root>
			<Command.Input placeholder="Search builds, pages and actions…" />
			<Command.List>
				<Command.Empty>Nothing matches.</Command.Empty>
				<Command.Group heading="Builds">
					{#each builds as b (b.id)}
						<Command.Item value="{b.name} {b.author}" onSelect={() => go(`/builds/${b.id}`)}>
							<span class="{coverClass(b.id)} !h-7 !w-[22px] !rounded-[6px] !text-[11px]"><span>{initials(b.name)}</span></span>
							<span class="flex-1 truncate">{b.name}</span>
							<span class="text-[12px] text-text-3">{b.score?.value ?? '–'}</span>
						</Command.Item>
					{/each}
				</Command.Group>
				<Command.Group heading="Pages">
					{#each [...nav, settingsNav] as n (n.href)}
						<Command.Item value="Open {n.label}" onSelect={() => go(n.href)}>
							<n.icon strokeWidth={1.8} />
							{n.label}
						</Command.Item>
					{/each}
				</Command.Group>
				<Command.Group heading="Appearance">
					<Command.Item value="Switch to light" onSelect={() => { setMode('light'); open = false; }}><SunIcon strokeWidth={1.8} />Switch to light</Command.Item>
					<Command.Item value="Switch to dark" onSelect={() => { setMode('dark'); open = false; }}><MoonIcon strokeWidth={1.8} />Switch to dark</Command.Item>
					<Command.Item value="Follow the system appearance" onSelect={() => { setMode('system'); open = false; }}><MonitorIcon strokeWidth={1.8} />Follow the system</Command.Item>
				</Command.Group>
			</Command.List>
			<div class="flex gap-4 border-t border-line px-4 py-2.5 text-[12px] text-text-3">
				<span><kbd>↑</kbd> <kbd>↓</kbd> to move</span>
				<span><kbd>Enter</kbd> to open</span>
				<span><kbd>Esc</kbd> to close</span>
			</div>
		</Command.Root>
	</Dialog.Content>
</Dialog.Root>
