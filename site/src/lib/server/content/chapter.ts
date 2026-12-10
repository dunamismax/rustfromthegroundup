// Turn one chapter file (src/chapters/NN-slug.md) into rendered segments.
//
// A chapter has:
//   # Lesson N: Title
//   > **What you'll learn:** ... / **Before you start:** ...
//   Prose sections (## ...)
//   Optional ## When the compiler says no (pairs of compile_fail/*.rs + *.txt includes)
//   ## Full Source (one or more {{#include ../../lessons/...}} blocks)
//   ## Run It (cargo run/test commands + expected output)
//   ## Check Yourself (<!-- course:quiz NN-slug -->)
//   ## Try It Yourself (3x ### Exercise M + statement + <!-- course:exercise ... -->)

import { unified } from 'unified';
import remarkParse from 'remark-parse';
import remarkGfm from 'remark-gfm';
import remarkRehype from 'remark-rehype';
import rehypeSlug from 'rehype-slug';
import rehypeAutolinkHeadings from 'rehype-autolink-headings';
import { toHtml } from 'hast-util-to-html';
import { toString as hastToString } from 'hast-util-to-string';
import type { Highlighter } from 'shiki';
import type { Element, Root as HastRoot, RootContent as HastContent } from 'hast';
import type { Root as MdRoot, RootContent as MdContent, Paragraph } from 'mdast';
import type { SearchSection, Segment, TocEntry } from '#lib/content/types.js';
import { rehypeShiki } from './highlight.js';
import { rewriteLinks } from './page.js';

const INCLUDE_RE = /^\{\{#include\s+\.\.\/\.\.\/(lessons\/[^\s}]+)\}\}$/;
const QUIZ_DIRECTIVE_RE = /^<!--\s*course:quiz\s+([a-z0-9-]+)\s*-->$/;
const EXERCISE_DIRECTIVE_RE = /^<!--\s*course:exercise\s+([a-z0-9-]+\/[a-z0-9-]+)\s*-->$/;
const COMPILE_FAIL_CODE_RE = /compile_fail\/(E\d{4})-([a-z0-9-]+)\.rs$/;

export const COMPILE_ERRORS_HEADING = 'When the compiler says no';
export const COMPILE_ERRORS_ID = 'when-the-compiler-says-no';
export const RUN_HEADING = 'Run It';
export const RUN_ID = 'run-it';

export interface Listing {
	/** Repository-relative path from `{{#include ../../lessons/...}}`. */
	path: string;
	/** Fence language, for example `rust,noplayground` or `c`. */
	lang: string;
}

export interface RawCompileError {
	code: string;
	title: string;
	id: string;
	sourcePath: string;
	diagnosticPath: string;
	intro: MdRoot;
	fix: MdRoot;
}

export interface ParsedChapter {
	/** Full H1 text, e.g. `Lesson 1: Hello, World!`. */
	heading: string;
	listings: Listing[];
	compileErrors: RawCompileError[];
	quizSlug: string | null;
	exerciseRefs: string[];
	body: MdRoot;
	run: MdRoot | null;
}

export interface RenderedCompileErrorProse {
	introHtml: string;
	fixHtml: string;
	searchText: string;
}

export interface RenderedChapter {
	segments: Segment[];
	toc: TocEntry[];
	sections: SearchSection[];
	description: string;
	runNotesHtml: string;
	compileErrorProse: RenderedCompileErrorProse[];
}

function mdText(node: MdContent | MdRoot): string {
	if ('value' in node) return node.value;
	if ('children' in node) return node.children.map((child) => mdText(child)).join('');
	return '';
}

function placeholder(tag: string, properties: Record<string, string>): Paragraph {
	return { type: 'paragraph', children: [], data: { hName: tag, hProperties: properties } };
}

function titleFromSlug(slug: string): string {
	const words = slug.split('-').filter(Boolean);
	if (words.length === 0) return 'Compiler error';
	return words[0][0].toUpperCase() + words[0].slice(1) + ' ' + words.slice(1).join(' ');
}

function parseCompileErrorsSection(nodes: MdContent[], chapterPath: string): RawCompileError[] {
	// Locate every compile_fail `.rs` include and its paired `.txt` include.
	const items: RawCompileError[] = [];
	const usedIds = new Set<string>();
	let cursor = 0;

	while (cursor < nodes.length) {
		const rsIndex = nodes.findIndex(
			(n, idx) =>
				idx >= cursor &&
				n.type === 'code' &&
				INCLUDE_RE.test(n.value.trim()) &&
				n.value.trim().endsWith('.rs}}')
		);
		if (rsIndex === -1) break;

		const rsNode = nodes[rsIndex];
		if (rsNode.type !== 'code') break;
		const rsMatch = INCLUDE_RE.exec(rsNode.value.trim());
		if (!rsMatch) throw new Error(`${chapterPath}: invalid compile_fail include`);
		const sourcePath = rsMatch[1];
		const codeMatch = COMPILE_FAIL_CODE_RE.exec(sourcePath);
		if (!codeMatch) {
			throw new Error(
				`${chapterPath}: compile_fail include must match EXXXX-name.rs: ${sourcePath}`
			);
		}
		const code = codeMatch[1];
		const fallbackTitle = `${titleFromSlug(codeMatch[2]).trim()} (${code})`;

		const txtIndex = nodes.findIndex(
			(n, idx) =>
				idx > rsIndex &&
				n.type === 'code' &&
				INCLUDE_RE.test(n.value.trim()) &&
				n.value.trim().endsWith('.txt}}')
		);
		if (txtIndex === -1) {
			throw new Error(`${chapterPath}: missing captured .txt include for ${sourcePath}`);
		}
		const txtNode = nodes[txtIndex];
		if (txtNode.type !== 'code') throw new Error(`${chapterPath}: unexpected node`);
		const txtMatch = INCLUDE_RE.exec(txtNode.value.trim());
		if (!txtMatch) throw new Error(`${chapterPath}: invalid captured .txt include`);
		const diagnosticPath = txtMatch[1];
		if (diagnosticPath !== sourcePath.replace(/\.rs$/, '.txt')) {
			throw new Error(
				`${chapterPath}: compile_fail .txt (${diagnosticPath}) does not match .rs (${sourcePath})`
			);
		}

		// Slice intro nodes between `cursor` and `rsIndex`, extracting an optional `###` title.
		const before = nodes.slice(cursor, rsIndex);
		let title = fallbackTitle;
		const introNodes: MdContent[] = [];
		for (const node of before) {
			if (node.type === 'heading' && node.depth === 3) {
				title = mdText(node)
					.replace(/^\d+\.\s*/, '')
					.trim();
			} else {
				introNodes.push(node);
			}
		}

		// Fix nodes run after `txtIndex` until the next `###` heading or next `.rs` include.
		let nextStart = nodes.length;
		for (let j = txtIndex + 1; j < nodes.length; j++) {
			const candidate = nodes[j];
			if (candidate.type === 'heading' && candidate.depth === 3) {
				nextStart = j;
				break;
			}
			if (
				candidate.type === 'code' &&
				INCLUDE_RE.test(candidate.value.trim()) &&
				candidate.value.trim().endsWith('.rs}}')
			) {
				nextStart = j;
				break;
			}
		}
		const fixNodes = nodes.slice(txtIndex + 1, nextStart);

		let id = `error-${code.toLowerCase()}-${codeMatch[2]}`;
		for (let n = 2; usedIds.has(id); n++) id = `error-${code.toLowerCase()}-${codeMatch[2]}-${n}`;
		usedIds.add(id);

		items.push({
			code,
			title,
			id,
			sourcePath,
			diagnosticPath,
			intro: { type: 'root', children: introNodes },
			fix: { type: 'root', children: fixNodes }
		});
		cursor = nextStart;
	}

	if (items.length === 0) {
		throw new Error(`${chapterPath}: "${COMPILE_ERRORS_HEADING}" has no compile_fail examples`);
	}
	return items;
}

export function parseChapter(markdown: string, chapterPath: string): ParsedChapter {
	const tree = unified().use(remarkParse).use(remarkGfm).parse(markdown);
	const nodes = tree.children;
	const heading = nodes[0]?.type === 'heading' && nodes[0].depth === 1 ? mdText(nodes[0]) : null;
	if (heading === null) throw new Error(`${chapterPath}: must start with a # Title heading`);

	const listings: Listing[] = [];
	const compileErrors: RawCompileError[] = [];
	const exerciseRefs: string[] = [];
	let quizSlug: string | null = null;
	const body: MdContent[] = [];
	let run: MdRoot | null = null;

	for (let i = 1; i < nodes.length; i++) {
		const node = nodes[i];

		if (
			node.type === 'heading' &&
			node.depth === 2 &&
			mdText(node).trim() === COMPILE_ERRORS_HEADING
		) {
			if (compileErrors.length > 0) {
				throw new Error(`${chapterPath}: more than one "${COMPILE_ERRORS_HEADING}" section`);
			}
			let end = i + 1;
			while (end < nodes.length) {
				const next = nodes[end];
				if (next.type === 'heading' && next.depth <= 2) break;
				end++;
			}
			compileErrors.push(...parseCompileErrorsSection(nodes.slice(i + 1, end), chapterPath));
			body.push(placeholder('compile-errors-section', {}));
			i = end - 1;
			continue;
		}

		if (node.type === 'heading' && node.depth === 2 && mdText(node).trim() === RUN_HEADING) {
			if (run) throw new Error(`${chapterPath}: more than one "${RUN_HEADING}" section`);
			let end = i + 1;
			while (end < nodes.length) {
				const next = nodes[end];
				if (next.type === 'heading' && next.depth <= 2) break;
				end++;
			}
			run = { type: 'root', children: nodes.slice(i + 1, end) };
			body.push(placeholder('run-section', {}));
			i = end - 1;
			continue;
		}

		if (node.type === 'code') {
			const includeMatch = INCLUDE_RE.exec(node.value.trim());
			if (includeMatch) {
				body.push(placeholder('source-listing', { dataIndex: String(listings.length) }));
				listings.push({ path: includeMatch[1], lang: node.lang ?? '' });
				continue;
			}
		}

		if (node.type === 'html') {
			const trimmed = node.value.trim();
			const quizMatch = QUIZ_DIRECTIVE_RE.exec(trimmed);
			if (quizMatch) {
				if (quizSlug !== null) throw new Error(`${chapterPath}: duplicate course:quiz directive`);
				quizSlug = quizMatch[1];
				body.push(placeholder('quiz-section', {}));
				continue;
			}
			const exMatch = EXERCISE_DIRECTIVE_RE.exec(trimmed);
			if (exMatch) {
				body.push(placeholder('exercise-card', { dataIndex: String(exerciseRefs.length) }));
				exerciseRefs.push(exMatch[1]);
				continue;
			}
			throw new Error(`${chapterPath}: unexpected raw HTML: ${node.value}`);
		}

		body.push(node);
	}

	return {
		heading,
		listings,
		compileErrors,
		quizSlug,
		exerciseRefs,
		body: { type: 'root', children: body },
		run
	};
}

function processor(highlighter: Highlighter) {
	return unified()
		.use(remarkRehype)
		.use(rehypeSlug)
		.use(rehypeAutolinkHeadings, {
			behavior: 'wrap',
			test: ['h2', 'h3', 'h4'],
			properties: { className: ['heading-anchor'] }
		})
		.use(rehypeShiki, { highlighter });
}

/**
 * Strip the standard single-line `cargo run -p ...` and `cargo test -p ...`
 * blocks from `## Run It` because `RunPanel` renders those with copy buttons.
 * Keep expected output blocks and any extra commands (e.g. Miri, fuzzing, CLI
 * flags) so nothing the chapter teaches is lost.
 */
function filterRunNotes(run: MdRoot, packageName: string): MdRoot {
	const basicRun = `cargo run -p ${packageName}`;
	const basicTest = `cargo test -p ${packageName}`;

	const isRedundantShell = (node: MdContent | undefined): boolean => {
		if (node?.type !== 'code') return false;
		const lang = (node.lang ?? '').toLowerCase();
		if (lang !== 'sh' && lang !== 'bash' && lang !== 'shell') return false;
		const lines = node.value
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		return lines.length > 0 && lines.every((l) => l === basicRun || l === basicTest);
	};

	const kept = run.children.filter((node, index) => {
		if (isRedundantShell(node)) return false;
		const next = run.children[index + 1];
		if (node.type === 'paragraph' && isRedundantShell(next)) return false;
		return true;
	});
	return { type: 'root', children: kept };
}

async function renderFragment(
	root: MdRoot,
	highlighter: Highlighter
): Promise<{ html: string; text: string }> {
	if (root.children.length === 0) return { html: '', text: '' };
	const pipeline = processor(highlighter);
	const hast: HastRoot = await pipeline.run(root);
	rewriteLinks(hast);
	return {
		html: toHtml(hast).trim(),
		text: hastToString(hast).replace(/\s+/g, ' ').trim()
	};
}

export async function renderChapter(
	chapter: ParsedChapter,
	packageName: string,
	highlighter: Highlighter
): Promise<RenderedChapter> {
	const pipeline = processor(highlighter);
	const hast: HastRoot = await pipeline.run(chapter.body);
	rewriteLinks(hast);

	const compileErrorProse: RenderedCompileErrorProse[] = [];
	for (const err of chapter.compileErrors) {
		const [intro, fix] = await Promise.all([
			renderFragment(err.intro, highlighter),
			renderFragment(err.fix, highlighter)
		]);
		compileErrorProse.push({
			introHtml: intro.html,
			fixHtml: fix.html,
			searchText: `${err.code} ${err.title} ${intro.text} ${fix.text}`.replace(/\s+/g, ' ').trim()
		});
	}

	const segments: Segment[] = [];
	const toc: TocEntry[] = [];
	let buffer: HastContent[] = [];
	let description = '';
	let fallbackDescription = '';
	const sections: SearchSection[] = [];
	let section: SearchSection = { id: '', heading: '', text: '' };
	const startSection = (next: SearchSection) => {
		section.text = section.text.replace(/\s+/g, ' ').trim();
		if (section.text || section.heading) sections.push(section);
		section = next;
	};

	const flush = () => {
		const html = toHtml({ type: 'root', children: buffer }).trim();
		if (html) segments.push({ kind: 'html', html });
		buffer = [];
	};

	for (const node of hast.children) {
		const element: Element | null = node.type === 'element' ? node : null;
		if (element?.tagName === 'compile-errors-section') {
			flush();
			segments.push({ kind: 'compile-errors' });
			toc.push({ depth: 2, id: COMPILE_ERRORS_ID, text: COMPILE_ERRORS_HEADING });
			startSection({
				id: COMPILE_ERRORS_ID,
				heading: COMPILE_ERRORS_HEADING,
				text: compileErrorProse.map((p) => p.searchText).join(' ')
			});
			continue;
		}
		if (element?.tagName === 'source-listing') {
			flush();
			segments.push({ kind: 'source', index: Number(element.properties.dataIndex) });
			continue;
		}
		if (element?.tagName === 'run-section') {
			flush();
			segments.push({ kind: 'run' });
			toc.push({ depth: 2, id: RUN_ID, text: RUN_HEADING });
			startSection({ id: RUN_ID, heading: RUN_HEADING, text: '' });
			continue;
		}
		if (element?.tagName === 'quiz-section') {
			flush();
			segments.push({ kind: 'quiz' });
			continue;
		}
		if (element?.tagName === 'exercise-card') {
			flush();
			segments.push({ kind: 'exercise', index: Number(element.properties.dataIndex) });
			continue;
		}
		if (element && (element.tagName === 'h2' || element.tagName === 'h3')) {
			const entry: TocEntry = {
				depth: element.tagName === 'h2' ? 2 : 3,
				id: String(element.properties.id),
				text: hastToString(element)
			};
			toc.push(entry);
			startSection({ id: entry.id, heading: entry.text, text: '' });
		} else if (element && element.tagName !== 'pre') {
			section.text += ` ${hastToString(element)}`;
		}
		if (!fallbackDescription && element?.tagName === 'blockquote') {
			const text = hastToString(element).replace(/\s+/g, ' ').trim();
			const learnMatch = /What you'll learn:\s*(.+?)(?:Before you start:|$)/.exec(text);
			if (learnMatch) fallbackDescription = learnMatch[1].trim();
		}
		if (!description && element?.tagName === 'p') {
			description = hastToString(element).replace(/\s+/g, ' ').trim();
		}
		buffer.push(node);
	}
	flush();
	startSection({ id: '', heading: '', text: '' });

	let runNotesHtml = '';
	if (chapter.run) {
		const notes: HastRoot = await pipeline.run(filterRunNotes(chapter.run, packageName));
		rewriteLinks(notes);
		runNotesHtml = toHtml(notes).trim();
	}

	return {
		segments,
		toc,
		sections,
		description: description || fallbackDescription,
		runNotesHtml,
		compileErrorProse
	};
}
