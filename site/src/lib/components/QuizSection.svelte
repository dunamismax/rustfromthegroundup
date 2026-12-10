<script lang="ts">
	import type { QuizQuestion } from '#lib/content/types.js';

	// Interactive "Check Yourself" quiz. Every answer key is produced by rustc
	// and the running snippet in CI. This is practice, not an exam.
	let { questions, slug }: { questions: QuizQuestion[]; slug: string } = $props();

	let chosen = $state<Record<string, number>>({});

	// Reset selections when navigating to a different lesson.
	$effect.pre(() => {
		void slug;
		chosen = {};
	});

	const answeredCount = $derived(questions.filter((q) => chosen[q.id] !== undefined).length);
	const correctCount = $derived(questions.filter((q) => chosen[q.id] === q.correctOption).length);

	const kindLabels: Record<QuizQuestion['kind'], string> = {
		output: 'Output',
		compile: 'Compiles?',
		panic: 'Panics?'
	};

	function pick(questionId: string, optionIndex: number) {
		chosen = { ...chosen, [questionId]: optionIndex };
	}

	function resetAll() {
		chosen = {};
	}
</script>

<div class="not-prose my-6 space-y-6">
	{#if answeredCount > 0}
		<div
			class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-line bg-sunken/60 px-4 py-2.5 text-sm"
			aria-live="polite"
		>
			<p class="font-medium text-ink">
				Score: <span class="font-mono text-accent">{correctCount} / {questions.length}</span>
				<span class="text-muted">({answeredCount} of {questions.length} answered)</span>
			</p>
			<button
				type="button"
				class="text-xs font-medium text-accent hover:underline"
				onclick={resetAll}
			>
				Reset quiz
			</button>
		</div>
	{/if}

	{#each questions as question, qIndex (question.id)}
		{@const selected = chosen[question.id]}
		{@const answered = selected !== undefined}
		{@const isRight = selected === question.correctOption}

		<fieldset class="rounded-xl border border-line bg-raised p-5 shadow-sm">
			<legend class="sr-only">Question {qIndex + 1}: {question.prompt}</legend>

			<div class="flex flex-wrap items-center gap-2">
				<span class="font-mono text-xs font-semibold text-ember">
					Question {qIndex + 1} of {questions.length}
				</span>
				<span class="rounded-full bg-sunken px-2 py-0.5 text-xs font-medium text-muted">
					{kindLabels[question.kind]}
				</span>
			</div>
			<p class="mt-2 font-semibold text-ink">{question.prompt}</p>

			<div
				class="mt-4 overflow-hidden rounded-lg border border-code-line bg-code [&_pre]:px-4 [&_pre]:py-3.5"
			>
				<!-- eslint-disable-next-line svelte/no-at-html-tags -- Shiki output built from verified quiz snippets -->
				{@html question.snippetHtml}
			</div>

			<div class="mt-4 grid gap-2">
				{#each question.options as option, optIndex (optIndex)}
					{@const isSelected = selected === optIndex}
					{@const isCorrectOption = optIndex === question.correctOption}
					{@const stateClass = !answered
						? 'border-line bg-canvas hover:border-accent hover:bg-accent-soft/40 text-ink'
						: isCorrectOption
							? 'border-success bg-success-soft text-ink'
							: isSelected
								? 'border-danger bg-danger-soft text-ink'
								: 'border-line bg-canvas text-muted'}

					<button
						type="button"
						class="flex w-full items-start gap-3 rounded-lg border px-3.5 py-2.5 text-left text-sm transition-colors {stateClass}"
						aria-pressed={isSelected}
						onclick={() => pick(question.id, optIndex)}
					>
						<span
							class="mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-full border border-line-strong font-mono text-xs font-semibold"
						>
							{String.fromCharCode(65 + optIndex)}
						</span>
						<span class="min-w-0 flex-1 font-mono text-[0.8125rem] whitespace-pre-wrap">
							{option}
						</span>
						{#if answered && isCorrectOption}
							<span class="shrink-0 text-xs font-semibold text-success">Correct</span>
						{:else if answered && isSelected}
							<span class="shrink-0 text-xs font-semibold text-danger">Not quite</span>
						{/if}
					</button>
				{/each}
			</div>

			{#if answered}
				<div
					class="mt-4 rounded-lg border p-4 text-sm {isRight
						? 'border-success/40 bg-success-soft/60'
						: 'border-danger/35 bg-danger-soft/50'}"
					aria-live="polite"
				>
					<p class="font-semibold {isRight ? 'text-success' : 'text-danger'}">
						{isRight ? 'Correct!' : 'Not quite — here is what actually happens:'}
					</p>
					<div class="prose prose-sm mt-2 max-w-none">
						<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from quiz explanation -->
						{@html question.explanationHtml}
					</div>
				</div>
			{/if}
		</fieldset>
	{/each}
</div>
