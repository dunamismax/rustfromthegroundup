import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { loadCourse } from './index.js';
import { courseRoot } from './paths.js';
import { parseSummary } from './summary.js';

// These tests read the real course: src/SUMMARY.md, all 64 chapters,
// lessons/, compile_fail/, exercises/, solutions/, and quizzes/.
const root = courseRoot();
const course = await loadCourse(root);
const summary = parseSummary(readFileSync(path.join(root, 'src/SUMMARY.md'), 'utf8'));
const chapterFiles = readdirSync(path.join(root, 'src/chapters')).filter((name) =>
	name.endsWith('.md')
);
const lessonDirs = readdirSync(path.join(root, 'lessons')).filter((name) => /^\d{2}-/.test(name));

describe('course content', () => {
	it('yields one lesson per SUMMARY.md chapter, numbered 1 to 64 across 8 parts', () => {
		const summaryChapters = summary.flatMap((part) => part.chapters);
		expect(course.lessons.map((lesson) => lesson.slug)).toEqual(
			summaryChapters.map((chapter) => chapter.slug)
		);
		expect(course.lessons.map((lesson) => lesson.number)).toEqual(
			Array.from({ length: 64 }, (_, i) => i + 1)
		);
		expect(course.parts.map((part) => part.number)).toEqual([1, 2, 3, 4, 5, 6, 7, 8]);
	});

	it('has unique slugs equal to directory, package, and chapter names', () => {
		const slugs = course.lessons.map((lesson) => lesson.slug);
		expect(new Set(slugs).size).toBe(slugs.length);
		expect(slugs.map((slug) => `${slug}.md`).sort()).toEqual([...chapterFiles].sort());
		expect([...slugs].sort()).toEqual([...lessonDirs].sort());
		for (const lesson of course.lessons) {
			expect(lesson.chapterPath).toBe(`src/chapters/${lesson.slug}.md`);
			expect(lesson.meta.packageName).toBe(`l${lesson.slug}`);
			expect(lesson.slug.startsWith(String(lesson.number).padStart(2, '0') + '-')).toBe(true);
		}
	});

	it('serves every included lesson source identical to the file on disk', () => {
		for (const lesson of course.lessons) {
			expect(lesson.sources.length, lesson.slug).toBeGreaterThan(0);
			for (const source of lesson.sources) {
				expect(source.contents).toBe(readFileSync(path.join(root, source.path), 'utf8'));
				expect(source.html).toContain('class="shiki');
				expect(source.githubUrl).toMatch(
					/^https:\/\/github\.com\/dunamismax\/rustfromthegroundup\/blob\/main\//
				);
			}
		}
		const bySlug = Object.fromEntries(course.lessons.map((lesson) => [lesson.slug, lesson]));
		expect(bySlug['64-capstone-key-value-store'].sources.map((s) => s.displayPath)).toEqual([
			'src/log.rs',
			'src/store.rs',
			'src/protocol.rs',
			'src/server.rs',
			'src/lib.rs',
			'src/main.rs',
			'tests/capstone_integration.rs',
			'fuzz/fuzz_targets/kv_log.rs'
		]);
		expect(bySlug['56-calling-rust-from-c'].sources.map((s) => s.displayPath)).toContain(
			'c_host/main.c'
		);
	});

	it('gives every lesson non-empty prose, description, run panel, quiz, and 3 exercises', () => {
		for (const lesson of course.lessons) {
			const htmlSegments = lesson.segments.filter((segment) => segment.kind === 'html');
			expect(htmlSegments.length, lesson.slug).toBeGreaterThan(0);
			expect(lesson.description.length, lesson.slug).toBeGreaterThan(20);
			expect(
				lesson.segments.filter((segment) => segment.kind === 'run'),
				lesson.slug
			).toHaveLength(1);
			expect(
				lesson.segments.filter((segment) => segment.kind === 'quiz'),
				lesson.slug
			).toHaveLength(1);
			expect(
				lesson.segments.filter((segment) => segment.kind === 'source'),
				lesson.slug
			).toHaveLength(lesson.sources.length);
			expect(
				lesson.segments.filter((segment) => segment.kind === 'exercise'),
				lesson.slug
			).toHaveLength(3);
			expect(lesson.exercises, lesson.slug).toHaveLength(3);
			expect(lesson.quiz.length, lesson.slug).toBeGreaterThanOrEqual(3);
		}
	});

	it('attaches all 30 checked compile-fail examples with captured diagnostics', () => {
		const allErrors = course.lessons.flatMap((lesson) => lesson.compileErrors);
		expect(allErrors).toHaveLength(30);
		for (const err of allErrors) {
			expect(err.code).toMatch(/^E\d{4}$/);
			expect(err.errorIndexUrl).toBe(`https://doc.rust-lang.org/error_codes/${err.code}.html`);
			expect(err.diagnostic).toContain(err.code);
			expect(err.source.html).toContain('class="shiki');
		}
	});

	it('attaches all 192 exercises and 256 quiz questions to their lessons', () => {
		const totalExercises = course.lessons.reduce((sum, l) => sum + l.exercises.length, 0);
		const totalQuizQuestions = course.lessons.reduce((sum, l) => sum + l.quiz.length, 0);
		expect(totalExercises).toBe(192);
		expect(totalQuizQuestions).toBe(256);

		const l01 = course.lessons[0];
		expect(l01.exercises.map((e) => e.packageName)).toEqual([
			'x01-1-custom-greeting',
			'x01-2-three-line-banner',
			'x01-3-e0423-fix-macro'
		]);
		expect(l01.exercises[0].command).toBe('cargo test -p x01-1-custom-greeting');
		expect(l01.exercises[2].isCompileFix).toBe(true);
		expect(l01.exercises[2].command).toBe('cargo check -p x01-3-e0423-fix-macro');
	});

	it('builds a valid TOC, unique listing ids, and prev/next chain', () => {
		const lessons = course.lessons;
		expect(lessons[0].prev).toBeNull();
		expect(lessons.at(-1)?.next).toBeNull();
		for (let i = 1; i < lessons.length; i++) {
			expect(lessons[i].prev?.slug).toBe(lessons[i - 1].slug);
			expect(lessons[i - 1].next?.slug).toBe(lessons[i].slug);
		}
		for (const lesson of lessons) {
			const html = lesson.segments.map((s) => (s.kind === 'html' ? s.html : '')).join('');
			const ids = lesson.toc.map((entry) => entry.id);
			expect(new Set(ids).size, lesson.slug).toBe(ids.length);
			for (const entry of lesson.toc) {
				if (entry.id === 'run-it' || entry.id === 'when-the-compiler-says-no') continue;
				expect(html, `${lesson.slug}#${entry.id}`).toContain(`id="${entry.id}"`);
			}
			const listingIds = [
				...lesson.sources.map((s) => s.id),
				...lesson.compileErrors.map((e) => e.source.id),
				...lesson.exercises.flatMap((ex) => [ex.starter.id, ex.solution.id])
			];
			expect(new Set(listingIds).size, lesson.slug).toBe(listingIds.length);
		}
	});

	it('highlights all code at build time and ships no raw markdown fences or unresolved includes', () => {
		for (const lesson of course.lessons) {
			for (const segment of lesson.segments) {
				if (segment.kind !== 'html') continue;
				expect(segment.html).not.toContain('```');
				expect(segment.html).not.toContain('{{#include');
				expect(segment.html).not.toContain('<!-- course:');
				expect(segment.html).not.toContain('<code class="language-');
			}
		}
	});
});
