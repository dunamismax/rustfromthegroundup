// The course content loader. It reads src/SUMMARY.md, src/index.md, every
// chapter, lesson sources, compile_fail examples + captured diagnostics,
// exercises + worked solutions, and quizzes from the repository at build time
// and returns typed, serializable objects. Lesson pages are prerendered, so
// none of this runs in production; the site never keeps its own copy.

import { readFile } from 'node:fs/promises';
import path from 'node:path';
import type {
	CompileErrorExample,
	Course,
	Lesson,
	LessonRef,
	Part,
	SourceFile,
	SourceLanguage
} from '#lib/content/types.js';
import type { Highlighter } from 'shiki';
import { parseChapter, renderChapter } from './chapter.js';
import { loadExercise } from './exercises.js';
import { getHighlighter, highlightToHtml } from './highlight.js';
import { parseLessonMeta } from './metadata.js';
import { courseRoot, findCourseRoot, githubBlobUrl, githubRawUrl } from './paths.js';
import { loadQuiz } from './quizzes.js';
import { parsePartSummaries, parseSummary, stripLessonPrefix } from './summary.js';

function languageForPath(repoPath: string): SourceLanguage {
	if (repoPath.endsWith('.rs')) return 'rust';
	if (repoPath.endsWith('.c') || repoPath.endsWith('.h')) return 'c';
	if (repoPath.endsWith('.toml')) return 'toml';
	return 'text';
}

function sourceId(prefix: string, displayPath: string): string {
	return `${prefix}-${displayPath.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`;
}

/** Read one repository file and highlight it with Shiki. */
async function loadSource(
	root: string,
	repoPath: string,
	displayPath: string,
	idPrefix: string,
	highlighter: Highlighter
): Promise<SourceFile> {
	const contents = await readFile(path.join(root, repoPath), 'utf8');
	const name = path.posix.basename(repoPath);
	const language = languageForPath(repoPath);
	return {
		path: repoPath,
		displayPath,
		name,
		id: sourceId(idPrefix, displayPath),
		language,
		contents,
		lineCount: contents.replace(/\n$/, '').split('\n').length,
		html: highlightToHtml(highlighter, contents, language),
		githubUrl: githubBlobUrl(repoPath),
		rawUrl: githubRawUrl(repoPath)
	};
}

export async function loadCourse(root: string = courseRoot()): Promise<Course> {
	const highlighter = await getHighlighter();
	const summary = parseSummary(await readFile(path.join(root, 'src/SUMMARY.md'), 'utf8'));
	const partSummaries = parsePartSummaries(await readFile(path.join(root, 'src/index.md'), 'utf8'));
	const lessons: Lesson[] = [];
	const parts: Part[] = [];

	for (const summaryPart of summary) {
		const summaryText = partSummaries.get(summaryPart.number);
		if (!summaryText) {
			throw new Error(`src/index.md: no "## The Eight Parts" entry for Part ${summaryPart.number}`);
		}
		const part: Part = {
			number: summaryPart.number,
			title: summaryPart.title,
			summary: summaryText,
			lessons: []
		};
		parts.push(part);

		for (const entry of summaryPart.chapters) {
			const chapterPath = `src/${entry.file}`;
			const lessonPrefix = `lessons/${entry.slug}/`;
			const [chapterMarkdown, cargoToml] = await Promise.all([
				readFile(path.join(root, chapterPath), 'utf8'),
				readFile(path.join(root, lessonPrefix, 'Cargo.toml'), 'utf8')
			]);

			const parsed = parseChapter(chapterMarkdown, chapterPath);
			const chapterTitle = stripLessonPrefix(parsed.heading, entry.number);
			if (chapterTitle !== entry.title) {
				throw new Error(
					`${chapterPath}: heading title "${chapterTitle}" does not match SUMMARY.md "${entry.title}"`
				);
			}

			const sources: SourceFile[] = [];
			for (const listing of parsed.listings) {
				if (!listing.path.startsWith(lessonPrefix)) {
					throw new Error(
						`${chapterPath}: source include outside ${lessonPrefix}: ${listing.path}`
					);
				}
				const displayPath = listing.path.slice(lessonPrefix.length);
				sources.push(await loadSource(root, listing.path, displayPath, 'source', highlighter));
			}

			const { meta, commands } = parseLessonMeta(
				entry.slug,
				cargoToml,
				sources.map((source) => source.displayPath)
			);

			const rendered = await renderChapter(parsed, meta.packageName, highlighter);

			const compileErrors: CompileErrorExample[] = await Promise.all(
				parsed.compileErrors.map(async (raw, idx) => {
					const displayPath = raw.sourcePath.startsWith(lessonPrefix)
						? raw.sourcePath.slice(lessonPrefix.length)
						: raw.sourcePath;
					const [source, diagnostic] = await Promise.all([
						loadSource(root, raw.sourcePath, displayPath, 'compile-fail', highlighter),
						readFile(path.join(root, raw.diagnosticPath), 'utf8')
					]);
					return {
						code: raw.code,
						errorIndexUrl: `https://doc.rust-lang.org/error_codes/${raw.code}.html`,
						title: raw.title,
						id: raw.id,
						introHtml: rendered.compileErrorProse[idx].introHtml,
						source,
						diagnostic: diagnostic.trimEnd(),
						fixHtml: rendered.compileErrorProse[idx].fixHtml
					};
				})
			);

			if (parsed.quizSlug !== entry.slug) {
				throw new Error(
					`${chapterPath}: expected <!-- course:quiz ${entry.slug} -->, got ${JSON.stringify(parsed.quizSlug)}`
				);
			}
			const quiz = await loadQuiz(root, entry.slug, highlighter);

			const exercises = await Promise.all(
				parsed.exerciseRefs.map((ref) => {
					const [refLesson, exerciseSlug] = ref.split('/');
					if (refLesson !== entry.slug || !exerciseSlug) {
						throw new Error(
							`${chapterPath}: exercise ref "${ref}" does not belong to ${entry.slug}`
						);
					}
					return loadExercise(root, entry.slug, exerciseSlug, highlighter);
				})
			);

			lessons.push({
				number: entry.number,
				slug: entry.slug,
				title: entry.title,
				part: { number: part.number, title: part.title },
				chapterPath,
				description: rendered.description,
				segments: rendered.segments,
				toc: rendered.toc,
				searchSections: rendered.sections,
				sources,
				compileErrors,
				exercises,
				quiz,
				runNotesHtml: rendered.runNotesHtml,
				meta,
				commands,
				prev: null,
				next: null
			});
			part.lessons.push({ number: entry.number, slug: entry.slug, title: entry.title });
		}
	}

	const ref = (lesson: Lesson): LessonRef => ({
		number: lesson.number,
		slug: lesson.slug,
		title: lesson.title
	});
	lessons.forEach((lesson, index) => {
		lesson.prev = index > 0 ? ref(lessons[index - 1]) : null;
		lesson.next = index < lessons.length - 1 ? ref(lessons[index + 1]) : null;
	});

	return { parts, lessons };
}

/**
 * Whether the repository's content is on disk. It is at build time and in
 * development; the production server only has the build. Routes that load
 * content are prerendered, but SvelteKit can still reach them at runtime for
 * an unknown path such as /lessons/nope, which should be a 404, not a 500.
 */
export function contentAvailable(): boolean {
	return findCourseRoot() !== null;
}

let cached: Promise<Course> | undefined;

/**
 * The course, loaded once per build. In development it is reloaded on every
 * call, so edits to chapters and lessons show up on refresh.
 */
export function getCourse(): Promise<Course> {
	if (import.meta.env.DEV) return loadCourse();
	cached ??= loadCourse();
	return cached;
}

export async function getLesson(slug: string): Promise<Lesson | undefined> {
	const course = await getCourse();
	return course.lessons.find((lesson) => lesson.slug === slug);
}
