// Load self-checking exercises and worked solutions from `exercises/<lesson>/<ex>/`
// and `solutions/<lesson>/<ex>.rs`.

import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { parse as parseToml } from 'smol-toml';
import type { Highlighter } from 'shiki';
import type { Exercise, SourceFile } from '#lib/content/types.js';
import { highlightToHtml } from './highlight.js';
import { githubBlobUrl, githubRawUrl } from './paths.js';

interface ExerciseCargoToml {
	package?: {
		name?: string;
	};
}

const HEADING_RE = /^\/\/!\s*#\s*Exercise\s+(\d+):\s*(.+)$/;
const COMPILE_FIX_RE = /^\d+-e\d{4}-/;

function buildRustSource(
	repoPath: string,
	displayPath: string,
	id: string,
	contents: string,
	highlighter: Highlighter
): SourceFile {
	return {
		path: repoPath,
		displayPath,
		name: path.posix.basename(repoPath),
		id,
		language: 'rust',
		contents,
		lineCount: contents.replace(/\n$/, '').split('\n').length,
		html: highlightToHtml(highlighter, contents, 'rust'),
		githubUrl: githubBlobUrl(repoPath),
		rawUrl: githubRawUrl(repoPath)
	};
}

export async function loadExercise(
	root: string,
	lessonSlug: string,
	exerciseSlug: string,
	highlighter: Highlighter
): Promise<Exercise> {
	const ref = `${lessonSlug}/${exerciseSlug}`;
	const exDir = path.join(root, 'exercises', lessonSlug, exerciseSlug);
	const cargoText = await readFile(path.join(exDir, 'Cargo.toml'), 'utf8');
	const parsed = parseToml(cargoText) as ExerciseCargoToml;
	const packageName = parsed.package?.name;
	if (!packageName) {
		throw new Error(`exercises/${ref}/Cargo.toml: missing [package].name`);
	}

	const starterRepoPath = `exercises/${ref}/src/lib.rs`;
	const solutionRepoPath = `solutions/${ref}.rs`;
	const [starterContents, solutionContents] = await Promise.all([
		readFile(path.join(root, starterRepoPath), 'utf8'),
		readFile(path.join(root, solutionRepoPath), 'utf8')
	]);

	const firstLine = starterContents.split('\n')[0]?.trim() ?? '';
	const match = HEADING_RE.exec(firstLine);
	if (!match) {
		throw new Error(`${starterRepoPath}: first line must be "//! # Exercise M: Title"`);
	}
	const number = Number(match[1]);
	const title = match[2].trim();
	const isCompileFix = COMPILE_FIX_RE.test(exerciseSlug);
	const command = isCompileFix ? `cargo check -p ${packageName}` : `cargo test -p ${packageName}`;

	const safeSlug = exerciseSlug.toLowerCase().replace(/[^a-z0-9]+/g, '-');
	return {
		number,
		slug: exerciseSlug,
		ref,
		packageName,
		title,
		isCompileFix,
		command,
		starter: buildRustSource(
			starterRepoPath,
			`exercises/${ref}/src/lib.rs`,
			`starter-${safeSlug}`,
			starterContents,
			highlighter
		),
		solution: buildRustSource(
			solutionRepoPath,
			`solutions/${ref}.rs`,
			`solution-${safeSlug}`,
			solutionContents,
			highlighter
		)
	};
}
