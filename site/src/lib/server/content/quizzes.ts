// Load and highlight quizzes from `quizzes/<slug>.toml` and `quizzes/<slug>/*.rs`.

import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { parse as parseToml } from 'smol-toml';
import { unified } from 'unified';
import remarkParse from 'remark-parse';
import remarkRehype from 'remark-rehype';
import rehypeStringify from 'rehype-stringify';
import type { Highlighter } from 'shiki';
import type { QuizKind, QuizQuestion } from '#lib/content/types.js';
import { highlightToHtml } from './highlight.js';

interface RawQuizFile {
	lesson?: string;
	question?: {
		id?: string;
		prompt?: string;
		snippet?: string;
		kind?: string;
		options?: string[];
		correct_option?: number;
		explanation?: string;
	}[];
}

const VALID_KINDS = new Set<QuizKind>(['output', 'compile', 'panic']);

async function renderExplanation(markdown: string): Promise<string> {
	const file = await unified()
		.use(remarkParse)
		.use(remarkRehype)
		.use(rehypeStringify)
		.process(markdown.trim());
	return String(file).trim();
}

export async function loadQuiz(
	root: string,
	slug: string,
	highlighter: Highlighter
): Promise<QuizQuestion[]> {
	const tomlPath = path.join(root, 'quizzes', `${slug}.toml`);
	const raw = parseToml(await readFile(tomlPath, 'utf8')) as RawQuizFile;
	if (raw.lesson !== slug) {
		throw new Error(`quizzes/${slug}.toml: expected lesson = "${slug}", got "${raw.lesson}"`);
	}
	const questions = raw.question ?? [];
	if (questions.length < 3) {
		throw new Error(`quizzes/${slug}.toml: expected at least 3 questions, got ${questions.length}`);
	}

	const result: QuizQuestion[] = [];
	for (const q of questions) {
		if (!q.id || !q.prompt || !q.snippet || !q.kind || !Array.isArray(q.options)) {
			throw new Error(`quizzes/${slug}.toml: malformed question entry`);
		}
		if (!VALID_KINDS.has(q.kind as QuizKind)) {
			throw new Error(`quizzes/${slug}.toml (${q.id}): unknown kind "${q.kind}"`);
		}
		if (
			typeof q.correct_option !== 'number' ||
			q.correct_option < 0 ||
			q.correct_option >= q.options.length
		) {
			throw new Error(`quizzes/${slug}.toml (${q.id}): invalid correct_option`);
		}
		const snippetText = await readFile(path.join(root, 'quizzes', slug, q.snippet), 'utf8');
		const explanation = (q.explanation ?? '').trim();
		if (!explanation) {
			throw new Error(`quizzes/${slug}.toml (${q.id}): empty explanation`);
		}
		result.push({
			id: q.id,
			prompt: q.prompt,
			kind: q.kind as QuizKind,
			snippetName: q.snippet,
			snippetHtml: highlightToHtml(highlighter, snippetText, 'rust'),
			options: q.options,
			correctOption: q.correct_option,
			explanation,
			explanationHtml: await renderExplanation(explanation)
		});
	}

	return result;
}
