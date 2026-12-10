<script lang="ts">
	import type { LessonMeta } from '#lib/content/types.js';

	// Small labels for what a lesson uses: Playground support, crates, unsafe/Miri, C interop.
	let { meta, compact = false }: { meta: LessonMeta; compact?: boolean } = $props();

	const badges = $derived.by(() => {
		const list: { label: string; title: string; tone: 'ember' | 'accent' | 'plain' }[] = [];
		if (meta.usesUnsafe) {
			list.push({
				label: 'unsafe + Miri',
				title: 'Teaches unsafe Rust and is verified under Miri',
				tone: 'accent'
			});
		}
		if (meta.usesCInterop) {
			list.push({
				label: 'C interop',
				title: 'Builds and links C code alongside Rust',
				tone: 'ember'
			});
		}
		for (const crate of meta.crates) {
			list.push({
				label: crate,
				title: `Uses the pinned ${crate} crate`,
				tone: 'ember'
			});
		}
		if (!compact && meta.multiFile) {
			list.push({
				label: 'multi-file',
				title: 'Organized across multiple source files in a Cargo package',
				tone: 'plain'
			});
		}
		if (!compact && meta.readsInput) {
			list.push({
				label: 'interactive',
				title: 'Reads input from stdin',
				tone: 'plain'
			});
		}
		if (!compact && meta.playground) {
			list.push({
				label: 'Playground',
				title: 'Standard library only — can run directly in the Rust Playground',
				tone: 'ember'
			});
		}
		return list;
	});

	const tones = {
		ember: 'bg-ember-soft text-ember',
		accent: 'bg-accent-soft text-accent',
		plain: 'bg-sunken text-muted'
	};
</script>

{#if badges.length}
	<ul class="flex flex-wrap gap-1.5" aria-label="Lesson requirements">
		{#each badges as badge (badge.label)}
			<li
				class="rounded-full px-2 py-0.5 text-xs font-medium {tones[badge.tone]}"
				title={badge.title}
			>
				{badge.label}
			</li>
		{/each}
	</ul>
{/if}
