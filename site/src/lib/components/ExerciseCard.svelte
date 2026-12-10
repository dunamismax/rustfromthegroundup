<script lang="ts">
	import type { Exercise } from '#lib/content/types.js';
	import CodeBlock from './CodeBlock.svelte';
	import CopyButton from './CopyButton.svelte';

	// Rendered immediately below each `### Exercise M` statement in the chapter:
	// shows the exact Cargo verification command plus disclosures for the starter
	// and worked solution (closed until opened).
	let {
		exercise
	}: {
		exercise: Omit<Exercise, 'starter' | 'solution'> & {
			starter: Omit<Exercise['starter'], 'contents'>;
			solution: Omit<Exercise['solution'], 'contents'>;
		};
	} = $props();

	const fullCommand = $derived(`cd exercises && ${exercise.command}`);
</script>

<div class="not-prose my-5 space-y-3 rounded-xl border border-line bg-raised p-4 sm:p-5">
	<div class="flex flex-wrap items-center gap-2 text-xs text-muted">
		<span class="rounded-full bg-ember-soft px-2 py-0.5 font-mono font-semibold text-ember">
			{exercise.isCompileFix ? 'compile-fix' : 'self-checking tests'}
		</span>
		<span>
			Edit <code class="rounded bg-sunken px-1 py-0.5 font-mono text-ink">
				{exercise.starter.displayPath}
			</code>, then check it:
		</span>
	</div>

	<div class="flex items-center gap-2 rounded-lg border border-code-line bg-code py-2.5 pr-2 pl-4">
		<!-- A scrollable region must be reachable by keyboard (WCAG 2.1.1). -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<pre
			tabindex="0"
			class="min-w-0 flex-1 overflow-x-auto font-mono text-[0.8125rem] text-code-ink"><code
				><span class="text-code-muted select-none">$ </span>{fullCommand}</code
			></pre>
		<CopyButton getText={() => fullCommand + '\n'} label="Copy" />
	</div>

	<div class="flex flex-col gap-2 pt-1">
		<details class="group">
			<summary
				class="cursor-pointer rounded-lg border border-line bg-canvas px-3.5 py-2 text-sm font-medium text-ink hover:border-line-strong"
			>
				<span class="group-open:hidden">View starter file ({exercise.starter.name})</span>
				<span class="hidden group-open:inline">Hide starter file</span>
			</summary>
			<div class="mt-2">
				<CodeBlock source={exercise.starter} />
			</div>
		</details>

		<details class="solution group">
			<summary
				class="cursor-pointer rounded-lg border border-line bg-canvas px-3.5 py-2 text-sm font-medium text-ink hover:border-line-strong"
			>
				<span class="group-open:hidden">Show worked solution for Exercise {exercise.number}</span>
				<span class="hidden group-open:inline">
					Hide worked solution for Exercise {exercise.number}
				</span>
			</summary>
			<div class="mt-2">
				<CodeBlock source={exercise.solution} />
			</div>
		</details>
	</div>
</div>
