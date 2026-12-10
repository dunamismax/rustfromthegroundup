// Types for course content. The loader in #lib/server/content/ builds these at
// build time from src/SUMMARY.md, src/chapters/*.md, lessons/, exercises/,
// solutions/, and quizzes/. Pages and components only ever see the plain,
// serializable objects below.

export type SourceLanguage = 'rust' | 'c' | 'toml' | 'text';

export interface SourceFile {
	/** Repository-relative path, for example `lessons/01-hello-world/src/main.rs`. */
	path: string;
	/** Path relative to the lesson directory (or file name for solutions), e.g. `src/main.rs`. */
	displayPath: string;
	/** File name, for example `main.rs`. */
	name: string;
	/** Anchor id of the rendered listing on the lesson page. */
	id: string;
	language: SourceLanguage;
	contents: string;
	lineCount: number;
	/** Shiki-highlighted HTML (github-dark-default). */
	html: string;
	/** The file on GitHub. */
	githubUrl: string;
	/** The raw file, for downloading. */
	rawUrl: string;
}

export interface LessonMeta {
	/** Cargo package name, for example `l01-hello-world`. */
	packageName: string;
	/** External crates listed in `[dependencies]` (excluding workspace lesson crates). */
	crates: string[];
	/** True when the lesson overrides `unsafe_code = "forbid"` (Lessons 54-56, 62). */
	usesUnsafe: boolean;
	/** True when the lesson reads from standard input. */
	readsInput: boolean;
	/** True when the lesson has more than one source file under `lessons/<slug>/`. */
	multiFile: boolean;
	/** True when the lesson has a C build step (`build.rs` or `c_host/`). */
	usesCInterop: boolean;
	/**
	 * True when the lesson can run directly in the Rust Playground: single-file
	 * `src/main.rs`, standard library only, no external crates, no C interop,
	 * and does not depend on local filesystem arguments or interactive stdin.
	 */
	playground: boolean;
	/** Why the lesson should be run locally when `playground` is false, or null. */
	localReason: string | null;
}

/** Cargo commands generated from the lesson package name. */
export interface Commands {
	run: string;
	test: string;
	miri: string | null;
}

export interface CompileErrorExample {
	/** Error code, for example `E0423`. */
	code: string;
	/** Link to the official Rust error index for this error code. */
	errorIndexUrl: string;
	/** Optional subsection title from the chapter (or derived from the file name). */
	title: string;
	/** Anchor id on the lesson page. */
	id: string;
	/** Rendered prose introducing the mistake, before the failing source. */
	introHtml: string;
	/** Failing Rust source file from `lessons/<slug>/compile_fail/EXXXX-*.rs`. */
	source: SourceFile;
	/** Exact captured plain-text diagnostic from `compile_fail/EXXXX-*.txt`. */
	diagnostic: string;
	/** Rendered prose explaining the fix, after the diagnostic. */
	fixHtml: string;
}

export type QuizKind = 'output' | 'compile' | 'panic';

export interface QuizQuestion {
	id: string;
	prompt: string;
	kind: QuizKind;
	/** File name under `quizzes/<slug>/`, for example `q1.rs`. */
	snippetName: string;
	/** Shiki-highlighted HTML of the Rust snippet. */
	snippetHtml: string;
	options: string[];
	correctOption: number;
	/** Rendered HTML explanation shown after answering. */
	explanationHtml: string;
	/** Plain text explanation for search/tests. */
	explanation: string;
}

export interface Exercise {
	/** 1-based exercise number. */
	number: number;
	/** Exercise folder slug, for example `1-custom-greeting`. */
	slug: string;
	/** Full directive reference, for example `01-hello-world/1-custom-greeting`. */
	ref: string;
	/** Cargo package name inside `exercises/`, for example `x01-1-custom-greeting`. */
	packageName: string;
	/** Exercise title from `//! # Exercise M: Title`. */
	title: string;
	/** True when the exercise is a compile-fix (`eXXXX`) checked with `cargo check`. */
	isCompileFix: boolean;
	/** Command learners run inside `exercises/` (`cargo test -p ...` or `cargo check -p ...`). */
	command: string;
	/** Starter `src/lib.rs` highlighted with Shiki. */
	starter: SourceFile;
	/** Worked solution from `solutions/<lesson>/<exercise>.rs`, highlighted with Shiki. */
	solution: SourceFile;
}

/** One part of a chapter's prose, between headings, for the search index. */
export interface SearchSection {
	/** Heading anchor id, or '' for the text before the first heading. */
	id: string;
	heading: string;
	text: string;
}

export interface TocEntry {
	depth: 2 | 3;
	id: string;
	text: string;
}

/**
 * The chapter body in order, split so that compile-error cards, source listings,
 * the run panel, the interactive quiz, and each exercise card are rendered by
 * components while the surrounding prose stays plain HTML.
 */
export type Segment =
	| { kind: 'html'; html: string }
	| { kind: 'compile-errors' }
	| { kind: 'source'; index: number }
	| { kind: 'run' }
	| { kind: 'quiz' }
	| { kind: 'exercise'; index: number };

export interface LessonRef {
	number: number;
	slug: string;
	title: string;
}

export interface PartRef {
	number: number;
	title: string;
}

export interface Lesson extends LessonRef {
	part: PartRef;
	/** Repository-relative path of the chapter, for example `src/chapters/01-hello-world.md`. */
	chapterPath: string;
	/** Plain text of the first prose paragraph or callout, for cards and meta descriptions. */
	description: string;
	segments: Segment[];
	toc: TocEntry[];
	/** Plain-text prose by section, for the search index; not sent to pages. */
	searchSections: SearchSection[];
	sources: SourceFile[];
	compileErrors: CompileErrorExample[];
	exercises: Exercise[];
	quiz: QuizQuestion[];
	/**
	 * Expected output and extra notes from the chapter's "Run It" section,
	 * rendered to HTML (shown inside RunPanel).
	 */
	runNotesHtml: string;
	meta: LessonMeta;
	commands: Commands;
	prev: LessonRef | null;
	next: LessonRef | null;
}

export interface Part extends PartRef {
	/** One line on what the part covers, from `src/index.md`. */
	summary: string;
	lessons: LessonRef[];
}

export interface Course {
	parts: Part[];
	lessons: Lesson[];
}
