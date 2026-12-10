// Derive lesson metadata and Cargo commands from `lessons/<slug>/Cargo.toml`
// and the lesson's file list. Nothing is duplicated in a hand-maintained table:
// `Cargo.toml` is already checked by `cargo xtask verify`.

import { parse as parseToml } from 'smol-toml';
import type { Commands, LessonMeta } from '#lib/content/types.js';

export const PINNED_NIGHTLY = 'nightly-2026-12-06';

interface LessonCargoToml {
	package?: {
		name?: string;
		metadata?: {
			course?: {
				reads_input?: boolean;
				run?: { args?: string[] }[];
			};
		};
	};
	dependencies?: Record<string, unknown>;
	'build-dependencies'?: Record<string, unknown>;
	lints?: {
		rust?: {
			unsafe_code?: string;
		};
	};
}

/**
 * Lessons that interact with local files/directories or C FFI/toolsmith APIs
 * cannot meaningfully run inside the Rust Playground even if they are single-file
 * std-only crates.
 */
const PLAYGROUND_LOCAL_REASONS: Record<string, string> = {
	'42-files-and-io': 'It reads and writes local files on disk',
	'54-unsafe-rust': 'It includes Miri-checked unsafe code best verified locally',
	'55-calling-c-from-rust': 'It compiles and links a local C source file via build.rs',
	'56-calling-rust-from-c': 'It builds a static library and links a C host program',
	'59-clippy-and-rustfmt': 'It demonstrates running cargo clippy and cargo fmt locally',
	'60-debugging': 'It demonstrates RUST_BACKTRACE and native debuggers locally',
	'61-benchmarking-and-profiling': 'It measures release-mode timing on your machine',
	'62-miri-and-undefined-behavior': 'It runs under Miri on a nightly toolchain'
};

export function parseLessonMeta(
	slug: string,
	cargoTomlText: string,
	sourceDisplayPaths: string[]
): { meta: LessonMeta; commands: Commands } {
	const parsed = parseToml(cargoTomlText) as LessonCargoToml;
	const packageName = parsed.package?.name;
	if (!packageName || packageName !== `l${slug}`) {
		throw new Error(
			`lessons/${slug}/Cargo.toml: expected package name "l${slug}", got ${JSON.stringify(packageName)}`
		);
	}

	const depNames = Object.keys(parsed.dependencies ?? {}).filter((dep) => !/^l\d{2}-/.test(dep));
	const buildDepNames = Object.keys(parsed['build-dependencies'] ?? {});
	const crates = [...new Set([...depNames, ...buildDepNames])].sort();

	const usesUnsafe = parsed.lints?.rust?.unsafe_code !== undefined;
	const readsInput = Boolean(parsed.package?.metadata?.course?.reads_input);
	const rsSources = sourceDisplayPaths.filter((p) => p.startsWith('src/') && p.endsWith('.rs'));
	const multiFile = sourceDisplayPaths.length > 1 || rsSources.length > 1;
	const usesCInterop =
		sourceDisplayPaths.some((p) => p.endsWith('.c') || p.endsWith('.h') || p === 'build.rs') ||
		buildDepNames.includes('cc');

	let localReason: string | null = PLAYGROUND_LOCAL_REASONS[slug] ?? null;
	if (!localReason) {
		if (usesCInterop) {
			localReason = 'It compiles and links C code alongside Rust';
		} else if (crates.length > 0) {
			localReason = `It depends on external crates (${crates.join(', ')})`;
		} else if (multiFile) {
			localReason = 'It spans multiple source files in a Cargo package';
		} else if (readsInput) {
			localReason = 'It reads interactive input from stdin';
		}
	}

	const playground = localReason === null;

	const meta: LessonMeta = {
		packageName,
		crates,
		usesUnsafe,
		readsInput,
		multiFile,
		usesCInterop,
		playground,
		localReason
	};

	const commands: Commands = {
		run: `cargo run -p ${packageName}`,
		test: `cargo test -p ${packageName}`,
		miri: usesUnsafe ? `cargo +${PINNED_NIGHTLY} miri test -p ${packageName}` : null
	};

	return { meta, commands };
}
