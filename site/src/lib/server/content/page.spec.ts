import { describe, expect, it } from 'vitest';
import { loadMarkdownPage, renderMarkdownPage, siteHref, termId } from './page.js';

describe('siteHref', () => {
	it('rewrites chapter, setup, glossary, and own-origin links', () => {
		expect(siteHref('chapters/01-hello-world.md')).toBe('/lessons/01-hello-world');
		expect(siteHref('02-variables-and-mutability.md#shadowing')).toBe(
			'/lessons/02-variables-and-mutability#shadowing'
		);
		expect(siteHref('../setup.md')).toBe('/setup');
		expect(siteHref('../glossary.md#o')).toBe('/glossary#o');
		expect(siteHref('https://rustfromthegroundup.com/lessons/11-ownership-and-moves')).toBe(
			'/lessons/11-ownership-and-moves'
		);
		expect(siteHref('https://cfromthegroundup.com/lessons/01-hello-world')).toBe(
			'https://cfromthegroundup.com/lessons/01-hello-world'
		);
	});
});

describe('renderMarkdownPage', () => {
	it('anchors glossary terms and rewrites chapter links', async () => {
		const page = await renderMarkdownPage(
			`# Glossary

Key terms.

## O

- **Ownership** ([Lesson 11](chapters/11-ownership-and-moves.md)): Each value has a single owner.
`,
			'src/glossary.md'
		);
		expect(page.title).toBe('Glossary');
		expect(page.toc).toEqual([{ depth: 2, id: 'o', text: 'O' }]);
		expect(page.terms).toEqual([
			{
				id: termId('Ownership'),
				term: 'Ownership',
				text: '(Lesson 11): Each value has a single owner.',
				section: 'o'
			}
		]);
		expect(page.html).toContain('href="/lessons/11-ownership-and-moves"');
	});

	it('loads the real src/glossary.md with 200+ anchored terms', async () => {
		const glossary = await loadMarkdownPage('glossary.md');
		expect(glossary.terms.length).toBeGreaterThanOrEqual(200);
		expect(glossary.html).not.toContain('.md"');
	});
});
