import { describe, expect, it } from 'vitest';
import { parseLessonMeta } from './metadata.js';

describe('parseLessonMeta', () => {
	it('marks single-file standard-library lessons without stdin as playground-eligible', () => {
		const toml = `[package]
name = "l01-hello-world"
version = "0.1.0"

[package.metadata.course]
reads_input = false
`;
		const { meta, commands } = parseLessonMeta('01-hello-world', toml, ['src/main.rs']);
		expect(meta.packageName).toBe('l01-hello-world');
		expect(meta.playground).toBe(true);
		expect(meta.localReason).toBeNull();
		expect(meta.crates).toEqual([]);
		expect(commands).toEqual({
			run: 'cargo run -p l01-hello-world',
			test: 'cargo test -p l01-hello-world',
			miri: null
		});
	});

	it('marks interactive, multi-file, crate-dependent, and unsafe lessons as local', () => {
		const stdinToml = `[package]
name = "l06-reading-input"
[package.metadata.course]
reads_input = true
`;
		expect(parseLessonMeta('06-reading-input', stdinToml, ['src/main.rs']).meta.playground).toBe(
			false
		);

		const crateToml = `[package]
name = "l40-error-types"
[dependencies]
thiserror.workspace = true
anyhow.workspace = true
`;
		const res = parseLessonMeta('40-error-types', crateToml, ['src/main.rs']);
		expect(res.meta.playground).toBe(false);
		expect(res.meta.crates).toEqual(['anyhow', 'thiserror']);

		const unsafeToml = `[package]
name = "l54-unsafe-rust"
[lints.rust]
unsafe_code = "warn"
`;
		const u = parseLessonMeta('54-unsafe-rust', unsafeToml, ['src/main.rs']);
		expect(u.meta.usesUnsafe).toBe(true);
		expect(u.commands.miri).toContain('miri test -p l54-unsafe-rust');
	});
});
