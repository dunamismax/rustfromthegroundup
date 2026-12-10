<script lang="ts">
	import { lessonPlaygroundLink, PLAYGROUND_ORIGIN } from '#lib/rust-playground.js';

	// Opens a standard-library lesson in play.rust-lang.org (Rust 2024 edition).
	let { fileHref }: { fileHref: string } = $props();

	let state = $state<'idle' | 'opening' | 'failed'>('idle');

	$effect.pre(() => {
		void fileHref;
		state = 'idle';
	});

	async function open() {
		const tab = window.open('', '_blank');
		if (tab) tab.opener = null;
		state = 'opening';
		try {
			const url = await lessonPlaygroundLink(fileHref);
			if (!tab) window.location.href = url;
			else if (!tab.closed) tab.location.href = url;
			state = 'idle';
		} catch {
			tab?.close();
			state = 'failed';
		}
	}
</script>

<div class="flex flex-wrap items-center gap-x-4 gap-y-2">
	<button
		type="button"
		class="inline-flex items-center gap-2 rounded-lg bg-accent px-4 py-2 text-sm font-semibold text-on-accent hover:bg-accent-hover disabled:opacity-70"
		disabled={state === 'opening'}
		onclick={open}
	>
		<svg class="size-4" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
			<path d="M8 5v14l11-7z" />
		</svg>
		{state === 'opening' ? 'Opening Rust Playground…' : 'Run in the Playground'}
	</button>
	<p class="text-sm text-muted" aria-live="polite">
		{#if state === 'failed'}
			Rust Playground did not answer. Try again, or run it locally with Cargo below.
		{:else}
			Runs this lesson in the official <a
				class="font-medium text-accent hover:underline"
				href={PLAYGROUND_ORIGIN}
			>
				Rust Playground
			</a>
			(Rust 2024 edition), nothing to install.
		{/if}
	</p>
</div>
