<script lang="ts">
	import type { ActivityEvent } from '#lib/api.js';
	import { ago, date } from '#lib/format.js';
	import GitCommitIcon from '@lucide/svelte/icons/git-commit-horizontal';
	import TagIcon from '@lucide/svelte/icons/tag';
	import PackageIcon from '@lucide/svelte/icons/package';
	import GitForkIcon from '@lucide/svelte/icons/git-fork';

	let { event, showBuild = true }: { event: ActivityEvent; showBuild?: boolean } = $props();
	const icons = { commit: GitCommitIcon, release: PackageIcon, tag: TagIcon, fork: GitForkIcon };
	const verbs = { commit: 'Commit', release: 'Release', tag: 'Tag', fork: 'Fork' };
	const Icon = $derived(icons[event.kind] ?? GitCommitIcon);
	const caption = $derived(
		[
			verbs[event.kind],
			showBuild ? event.buildName : null,
			event.actor,
			event.timeIsEstimate ? `first seen ${ago(event.createdAt)}` : ago(event.createdAt)
		]
			.filter(Boolean)
			.join(' · ')
	);
</script>

<svelte:element
	this={event.url ? 'a' : 'div'}
	href={event.url ?? undefined}
	target={event.url ? '_blank' : undefined}
	rel={event.url ? 'noopener noreferrer' : undefined}
	data-reveal
	class="grid grid-cols-[auto_minmax(0,1fr)] items-start gap-3 rounded-md p-2.5 transition-colors duration-150 hover:bg-hover"
>
	<span class="mt-0.5 grid size-8 place-items-center rounded-sm bg-sunken text-text-2">
		<Icon class="size-4" strokeWidth={1.8} />
	</span>
	<span class="flex min-w-0 flex-col gap-0.5">
		<span class="truncate text-[14px] font-semibold text-text">{event.title || verbs[event.kind]}</span>
		<span class="truncate text-[12px] text-text-3" title={date(event.createdAt, true)}>{caption}</span>
	</span>
</svelte:element>
