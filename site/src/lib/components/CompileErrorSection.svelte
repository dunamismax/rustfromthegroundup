<script lang="ts">
	import type { CompileErrorExample } from '#lib/content/types.js';
	import CodeBlock from './CodeBlock.svelte';

	// "When the compiler says no": deliberate compile-fail examples whose real
	// error codes are verified in CI and whose rustc diagnostics are captured
	// from the pinned toolchain.
	let {
		examples
	}: {
		examples: (Omit<CompileErrorExample, 'source'> & {
			source: Omit<CompileErrorExample['source'], 'contents'>;
		})[];
	} = $props();
</script>

<section id="when-the-compiler-says-no" aria-labelledby="compile-errors-heading" class="my-10">
	<div class="prose max-w-prose">
		<h2 id="compile-errors-heading">
			<a class="heading-anchor" href="#when-the-compiler-says-no">When the compiler says no</a>
		</h2>
	</div>

	<div class="mt-6 space-y-8">
		{#each examples as example (example.id)}
			<div
				id={example.id}
				class="rounded-xl border border-danger/30 bg-raised p-5 shadow-sm sm:p-6"
			>
				<div class="flex flex-wrap items-center gap-3">
					<a
						href={example.errorIndexUrl}
						class="inline-flex items-center rounded-full bg-danger-soft px-2.5 py-0.5 font-mono text-xs font-semibold text-danger hover:underline"
						title="Read {example.code} in the official Rust Error Codes Index"
					>
						{example.code}
					</a>
					<h3 class="text-lg font-semibold tracking-tight text-ink">{example.title}</h3>
					<a
						href={example.errorIndexUrl}
						class="ml-auto text-xs font-medium text-accent hover:underline"
					>
						Rust error index &rarr;
					</a>
				</div>

				{#if example.introHtml}
					<div class="prose mt-4 max-w-prose">
						<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from chapter prose -->
						{@html example.introHtml}
					</div>
				{/if}

				<CodeBlock source={example.source} />

				<div class="not-prose mt-4 overflow-hidden rounded-xl border border-danger/35 bg-code">
					<div
						class="flex items-center justify-between border-b border-code-line bg-code-bar px-4 py-1.5 text-xs"
					>
						<span class="font-mono font-semibold text-code-danger">rustc {example.code}</span>
						<span class="text-code-muted">captured compiler output</span>
					</div>
					<!-- A scrollable region must be reachable by keyboard (WCAG 2.1.1). -->
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<pre
						tabindex="0"
						class="overflow-x-auto px-4 py-3.5 font-mono text-[0.8125rem] leading-relaxed text-code-ink"><code
							>{example.diagnostic}</code
						></pre>
				</div>

				{#if example.fixHtml}
					<div class="prose mt-5 max-w-prose">
						<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from chapter prose -->
						{@html example.fixHtml}
					</div>
				{/if}
			</div>
		{/each}
	</div>
</section>
