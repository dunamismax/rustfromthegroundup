import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { error } from '@sveltejs/kit';
import { contentAvailable, getCourse } from '#lib/server/content/index.js';
import { courseRoot } from '#lib/server/content/paths.js';
import { zipFiles } from '#lib/server/content/zip.js';
import type { EntryGenerator, RequestHandler } from './$types';

// Zip downloads, prerendered:
//   /downloads/rust-from-the-ground-up.zip  whole course workspace (lessons, exercises, solutions, quizzes)
//   /downloads/<lesson-slug>.zip            one lesson's package files, exercises, and solutions
export const prerender = true;

const COURSE = 'rust-from-the-ground-up';
const SKIP_DIRS = new Set(['target', 'node_modules', '.git']);

export const entries: EntryGenerator = async () => {
	const course = await getCourse();
	return [{ name: COURSE }, ...course.lessons.map((lesson) => ({ name: lesson.slug }))];
};

async function collectDir(
	root: string,
	relDir: string,
	destPrefix: string,
	files: Record<string, string>
): Promise<void> {
	const entries = await readdir(path.join(root, relDir), { withFileTypes: true });
	for (const entry of entries) {
		if (SKIP_DIRS.has(entry.name)) continue;
		const relPath = `${relDir}/${entry.name}`;
		const destPath = `${destPrefix}/${entry.name}`;
		if (entry.isDirectory()) {
			await collectDir(root, relPath, destPath, files);
		} else if (entry.isFile()) {
			// Skip binary seed files (e.g. .bin) so utf8 zip stays clean text.
			if (entry.name.endsWith('.bin')) continue;
			files[destPath] = await readFile(path.join(root, relPath), 'utf8');
		}
	}
}

async function courseFiles(): Promise<Record<string, string>> {
	const root = courseRoot();
	const files: Record<string, string> = {};
	for (const name of [
		'README.md',
		'LICENSE',
		'Cargo.toml',
		'Cargo.lock',
		'rust-toolchain.toml',
		'clippy.toml',
		'rustfmt.toml'
	]) {
		files[`${COURSE}/${name}`] = await readFile(path.join(root, name), 'utf8');
	}
	await Promise.all([
		collectDir(root, 'lessons', `${COURSE}/lessons`, files),
		collectDir(root, 'exercises', `${COURSE}/exercises`, files),
		collectDir(root, 'solutions', `${COURSE}/solutions`, files),
		collectDir(root, 'quizzes', `${COURSE}/quizzes`, files)
	]);
	return files;
}

export const GET: RequestHandler = async ({ params }) => {
	if (!contentAvailable()) error(404, 'Not found');
	let files: Record<string, string>;
	if (params.name === COURSE) {
		files = await courseFiles();
	} else {
		const lesson = (await getCourse()).lessons.find((candidate) => candidate.slug === params.name);
		if (!lesson) error(404, 'Not found');
		const root = courseRoot();
		files = {};
		await collectDir(root, `lessons/${lesson.slug}`, `${lesson.slug}`, files);
		await collectDir(root, `exercises/${lesson.slug}`, `${lesson.slug}/exercises`, files);
		for (const ex of lesson.exercises) {
			files[`${lesson.slug}/solutions/${ex.slug}.rs`] = ex.solution.contents;
		}
	}
	return new Response(new Uint8Array(zipFiles(files)), {
		headers: { 'content-type': 'application/zip' }
	});
};
