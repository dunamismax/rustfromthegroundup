import { describe, expect, it } from 'vitest';
import { getHighlighter } from './highlight.js';
import { parseChapter, renderChapter } from './chapter.js';

const highlighter = await getHighlighter();

describe('parseChapter and renderChapter', () => {
	it('parses compile_fail cards, full source includes, run panel, quiz, and exercises', async () => {
		const md = `# Lesson 1: Hello, World!

> **What you'll learn:** how \`println!\` works.
>
> **Before you start:** Follow [Setting Up](../setup.md).

Intro paragraph about Rust.

## When the compiler says no

Forgetting \`!\` fails:

\`\`\`rust,noplayground
{{#include ../../lessons/01-hello-world/compile_fail/E0423-missing-bang.rs}}
\`\`\`

The compiler prints:

\`\`\`text
{{#include ../../lessons/01-hello-world/compile_fail/E0423-missing-bang.txt}}
\`\`\`

Add \`!\` to fix it.

## Full Source

\`\`\`rust,noplayground
{{#include ../../lessons/01-hello-world/src/main.rs}}
\`\`\`

## Run It

\`\`\`sh
cargo run -p l01-hello-world
\`\`\`

You should see:

\`\`\`text
Hello, World!
\`\`\`

## Check Yourself

<!-- course:quiz 01-hello-world -->

## Try It Yourself

### Exercise 1: Custom Greeting

Return \`"Hello, Rust!"\`.

<!-- course:exercise 01-hello-world/1-custom-greeting -->
`;
		const parsed = parseChapter(md, 'src/chapters/01-hello-world.md');
		expect(parsed.heading).toBe('Lesson 1: Hello, World!');
		expect(parsed.compileErrors).toHaveLength(1);
		expect(parsed.compileErrors[0].code).toBe('E0423');
		expect(parsed.listings).toEqual([
			{ path: 'lessons/01-hello-world/src/main.rs', lang: 'rust,noplayground' }
		]);
		expect(parsed.quizSlug).toBe('01-hello-world');
		expect(parsed.exerciseRefs).toEqual(['01-hello-world/1-custom-greeting']);

		const rendered = await renderChapter(parsed, 'l01-hello-world', highlighter);
		expect(rendered.description).toBe('Intro paragraph about Rust.');
		expect(rendered.segments.map((s) => s.kind)).toEqual([
			'html',
			'compile-errors',
			'html',
			'source',
			'run',
			'html',
			'quiz',
			'html',
			'exercise'
		]);
		expect(rendered.runNotesHtml).toContain('Hello, World!');
		expect(rendered.runNotesHtml).not.toContain('cargo run -p l01-hello-world');
		expect(rendered.compileErrorProse[0].fixHtml).toContain('Add');
	});

	it('rejects unexpected raw HTML', () => {
		expect(() => parseChapter('# Lesson 1: Test\n\n<div>bad</div>\n', 'test.md')).toThrow(
			/unexpected raw HTML/
		);
	});
});
