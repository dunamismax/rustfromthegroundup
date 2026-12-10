// Pull the comments out of a lesson source file, for the search index. In this
// course the comments are the lesson, so they are what learners search for.

import type { SourceLanguage } from '#lib/content/types.js';

/** The text of every comment in Rust or C source, without comment markers or banners. */
export function slashComments(source: string): string {
	const parts: string[] = [];
	// Skip string literals so "//" or "/*" inside them is not treated as a comment.
	// Rust char literals like 'a' and lifetimes like 'a are skipped safely by
	// only matching simple char escapes or single-char literals.
	const pattern = /"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])'|\/\*([\s\S]*?)\*\/|\/\/[!/]?([^\n]*)/g;
	for (const match of source.matchAll(pattern)) {
		const block = match[1] ?? match[2];
		if (block !== undefined) parts.push(block);
	}
	return clean(parts.join('\n').replace(/^[ \t]*\*+/gm, ''));
}

/** The text of every `#` comment in a TOML file. */
export function hashComments(source: string): string {
	const lines = source.split('\n').filter((line) => line.trimStart().startsWith('#'));
	return clean(lines.map((line) => line.trimStart().replace(/^#+/, '')).join('\n'));
}

export function extractSourceComments(source: string, language: SourceLanguage): string {
	if (language === 'toml') return hashComments(source);
	if (language === 'rust' || language === 'c') return slashComments(source);
	return '';
}

/**
 * Drop banner rules such as "--- LESSON START ---" and "====" and collapse
 * whitespace so search excerpts read cleanly.
 */
function clean(text: string): string {
	return text
		.split('\n')
		.map((line) => line.replace(/[=|]{3,}|[|]/g, ' ').trim())
		.filter(
			(line) =>
				line &&
				!/^-{2,}\s*LESSON (START|END)\s*-{2,}$/.test(line) &&
				!/^KEY TAKEAWAYS:?$/.test(line)
		)
		.join(' ')
		.replace(/\s+/g, ' ')
		.trim();
}
