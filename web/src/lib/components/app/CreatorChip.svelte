<script lang="ts">
	// A creator's X profile: their profile picture (loaded through unavatar.io) with the handle, linking to x.com.
	let { handle }: { handle: string } = $props();
	let failed = $state(false);
</script>

<a
	href="https://x.com/{handle}"
	target="_blank"
	rel="noopener noreferrer"
	class="inline-flex h-9 items-center gap-2 rounded-full border border-line bg-panel py-1 pl-1 pr-3 text-[13px] font-semibold text-text transition-colors duration-150 hover:border-line-strong hover:bg-hover"
>
	{#if failed}
		<span class="grid size-7 place-items-center rounded-full bg-sunken text-[12px] text-text-2" aria-hidden="true">{handle.charAt(0).toUpperCase()}</span>
	{:else}
		<img
			src="https://unavatar.io/x/{handle}?fallback=false"
			alt=""
			width="28"
			height="28"
			loading="lazy"
			referrerpolicy="no-referrer"
			class="size-7 rounded-full bg-sunken object-cover"
			onerror={() => (failed = true)}
		/>
	{/if}
	@{handle}
</a>
