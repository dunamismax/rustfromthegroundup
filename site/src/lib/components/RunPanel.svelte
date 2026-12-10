<script lang="ts">
	import type { Commands, LessonMeta } from '#lib/content/types.js';
	import CopyButton from './CopyButton.svelte';
	import RunInPlayground from './RunInPlayground.svelte';

	// "Run It": optional Rust Playground launcher, Cargo commands (identical on
	// Linux, macOS, and Windows), expected output from the chapter, and zip download.
	let {
		slug,
		meta,
		commands,
		notesHtml,
		fileCount
	}: {
		slug: string;
		meta: LessonMeta;
		commands: Commands;
		notesHtml: string;
		fileCount: number;
	} = $props();

	const allCommands = $derived(
		[commands.run, commands.test, ...(commands.miri ? [commands.miri] : [])].join('\n') + '\n'
	);
</script>

<section id="run-it" aria-labelledby="run-heading" class="not-prose my-10">
	<h2 id="run-heading" class="text-2xl font-bold tracking-tight">
		<a class="hover:underline" href="#run-it">Run It</a>
	</h2>

	<div class="mt-4 mb-6">
		{#if meta.playground}
			<RunInPlayground fileHref="/lessons/{slug}/files/src/main.rs" />
		{:else if meta.localReason}
			<p class="text-sm text-muted">
				{meta.localReason}, so run this lesson locally with Cargo (works natively on macOS, Linux,
				and Windows).
			</p>
		{/if}
	</div>

	<div class="overflow-hidden rounded-xl border border-line bg-raised">
		<div class="flex flex-wrap items-center justify-between gap-2 border-b border-line px-4 py-2.5">
			<span class="text-xs font-medium text-muted">
				Run from the repository root (identical on Linux, macOS, and Windows)
			</span>
			<a
				class="text-xs font-medium text-accent hover:underline"
				href="/downloads/{slug}.zip"
				download="{slug}.zip"
			>
				Download lesson{fileCount > 1 ? ` (${fileCount} files + exercises)` : ' + exercises'} (.zip)
			</a>
		</div>

		<div class="space-y-4 p-4 sm:p-5">
			<div class="flex items-start gap-2 rounded-lg border border-code-line bg-code py-3 pr-2 pl-4">
				<!-- A scrollable region must be reachable by keyboard (WCAG 2.1.1). -->
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<pre
					tabindex="0"
					class="min-w-0 flex-1 overflow-x-auto font-mono text-[0.8125rem] leading-relaxed text-code-ink"><code
						><span class="text-code-muted select-none">$ </span>{commands.run}
<span class="text-code-muted select-none">$ </span>{commands.test}{#if commands.miri}
							<span class="text-code-muted select-none">$ </span>{commands.miri}{/if}</code
					></pre>
				<CopyButton getText={() => allCommands} label="Copy" />
			</div>

			<p class="text-xs text-muted">
				First time? Install Rust once with <code
					class="rounded bg-sunken px-1 py-0.5 font-mono text-ink"
				>
					rustup
				</code>
				and clone the course in the
				<a class="font-medium text-accent hover:underline" href="/setup">setup guide</a>.
			</p>
		</div>
	</div>

	{#if notesHtml}
		<div class="prose mt-6 max-w-prose">
			<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the chapter's Run It section -->
			{@html notesHtml}
		</div>
	{/if}
</section>
