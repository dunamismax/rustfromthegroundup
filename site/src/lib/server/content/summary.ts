// Parse src/SUMMARY.md (the mdBook table of contents) into parts and chapters.
//
// The format is:
//
//   # Part 1: First Steps
//
//   - [Lesson 1: Hello, World!](chapters/01-hello-world.md)
//
// Prefix links (Introduction, Setting Up) before the first part heading and
// suffix links after `---` (Glossary) are skipped.

export interface SummaryChapter {
	/** Clean lesson title without the `Lesson N: ` prefix, e.g. `Hello, World!`. */
	title: string;
	/** Full heading text as written in SUMMARY.md, e.g. `Lesson 1: Hello, World!`. */
	heading: string;
	/** Path relative to src/, for example `chapters/01-hello-world.md`. */
	file: string;
	/** The chapter file name without `.md`, for example `01-hello-world`. */
	slug: string;
	number: number;
}

export interface SummaryPart {
	number: number;
	title: string;
	chapters: SummaryChapter[];
}

const PART_RE = /^# Part (\d+): (.+)$/;
const LINK_RE = /^- \[(.+)\]\((chapters\/((\d+)-[a-z0-9-]+)\.md)\)$/;
const LESSON_PREFIX_RE = /^Lesson (\d+):\s*(.+)$/;

/** Strip the `Lesson N: ` prefix from a heading or SUMMARY link label. */
export function stripLessonPrefix(heading: string, expectedNumber?: number): string {
	const match = LESSON_PREFIX_RE.exec(heading.trim());
	if (!match) return heading.trim();
	if (expectedNumber !== undefined && Number(match[1]) !== expectedNumber) {
		throw new Error(`heading "${heading}" does not match lesson number ${expectedNumber}`);
	}
	return match[2].trim();
}

export function parseSummary(text: string): SummaryPart[] {
	const parts: SummaryPart[] = [];
	for (const raw of text.split('\n')) {
		const line = raw.trim();
		if (line === '---' && parts.length > 0) break;
		const part = PART_RE.exec(line);
		if (part) {
			parts.push({ number: Number(part[1]), title: part[2].trim(), chapters: [] });
			continue;
		}
		const link = LINK_RE.exec(line);
		if (link) {
			const current = parts.at(-1);
			if (!current) continue;
			const number = Number(link[4]);
			const heading = link[1].trim();
			current.chapters.push({
				title: stripLessonPrefix(heading, number),
				heading,
				file: link[2],
				slug: link[3],
				number
			});
			continue;
		}
		if (line.startsWith('- [') && parts.length > 0) {
			throw new Error(`SUMMARY.md: cannot parse chapter link: ${line}`);
		}
	}
	return parts;
}

const PART_BLURB_RE = /^(?:\d+\.|-)\s+\*\*Part (\d+): [^*]+\*\*\s*(?:--|—)\s*(.+)$/;

/**
 * One-line descriptions of each part from the "## The Eight Parts" list in
 * `src/index.md`, with inline markdown code backticks stripped for plain text.
 */
export function parsePartSummaries(indexMarkdown: string): Map<number, string> {
	const start = indexMarkdown.search(/^## The Eight Parts$/m);
	if (start === -1) return new Map();
	const afterHeading = indexMarkdown.slice(start).replace(/^## The Eight Parts\r?\n/, '');
	const nextHeading = afterHeading.search(/^## /m);
	const section = nextHeading === -1 ? afterHeading : afterHeading.slice(0, nextHeading);
	// Join each item's continuation lines onto it.
	const items = section.replace(/\r?\n {2,}/g, ' ').split(/\r?\n/);
	const summaries = new Map<number, string>();
	for (const item of items) {
		const match = PART_BLURB_RE.exec(item.trim());
		if (match) {
			const clean = match[2]
				.replace(/`([^`]+)`/g, '$1')
				.replace(/\.$/, '')
				.trim();
			summaries.set(Number(match[1]), clean);
		}
	}
	return summaries;
}
