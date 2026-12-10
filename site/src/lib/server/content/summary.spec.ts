import { describe, expect, it } from 'vitest';
import { parsePartSummaries, parseSummary, stripLessonPrefix } from './summary.js';

describe('parseSummary', () => {
	it('parses parts and numbered lessons while skipping prefix and suffix pages', () => {
		const md = `# Summary

[Introduction](index.md)
[Setting Up](setup.md)

# Part 1: First Steps

- [Lesson 1: Hello, World!](chapters/01-hello-world.md)
- [Lesson 2: Variables and Mutability](chapters/02-variables-and-mutability.md)

# Part 2: Ownership

- [Lesson 10: Stack and Heap](chapters/10-stack-and-heap.md)

---

[Glossary](glossary.md)
`;
		expect(parseSummary(md)).toEqual([
			{
				number: 1,
				title: 'First Steps',
				chapters: [
					{
						number: 1,
						slug: '01-hello-world',
						file: 'chapters/01-hello-world.md',
						heading: 'Lesson 1: Hello, World!',
						title: 'Hello, World!'
					},
					{
						number: 2,
						slug: '02-variables-and-mutability',
						file: 'chapters/02-variables-and-mutability.md',
						heading: 'Lesson 2: Variables and Mutability',
						title: 'Variables and Mutability'
					}
				]
			},
			{
				number: 2,
				title: 'Ownership',
				chapters: [
					{
						number: 10,
						slug: '10-stack-and-heap',
						file: 'chapters/10-stack-and-heap.md',
						heading: 'Lesson 10: Stack and Heap',
						title: 'Stack and Heap'
					}
				]
			}
		]);
	});

	it('throws on a malformed chapter link inside a part', () => {
		const md = `# Part 1: First Steps\n\n- [Bad Link](not-a-chapter.md)\n`;
		expect(() => parseSummary(md)).toThrow(/cannot parse chapter link/);
	});

	it('rejects mismatched lesson numbers in headings', () => {
		expect(() => stripLessonPrefix('Lesson 2: Wrong', 1)).toThrow(/does not match/);
	});
});

describe('parsePartSummaries', () => {
	it('extracts multi-line numbered part descriptions from src/index.md', () => {
		const md = `# Rust From The Ground Up

## The Eight Parts

1. **Part 1: First Steps** — \`rustup\`, Cargo,
   and a times-table quiz.
2. **Part 2: Ownership** — moves and borrowing.

## Quick Start
`;
		const map = parsePartSummaries(md);
		expect(map.get(1)).toBe('rustup, Cargo, and a times-table quiz');
		expect(map.get(2)).toBe('moves and borrowing');
	});
});
