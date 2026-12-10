import { describe, expect, it } from 'vitest';
import { extractSourceComments, slashComments } from './comments.js';

describe('slashComments', () => {
	it('extracts inner doc, outer doc, line, and block comments from Rust source', () => {
		const code = `//! # Lesson 11: Ownership and Moves
//!
//! Explains OWNERSHIP and moving values.

// --- LESSON START ---
fn main() {
    let url = "https://example.com // not a comment";
    let ch = '/';
    /// Outer doc note on helper.
    /* Block comment
     * explaining RAII.
     */
    println!("{url} {ch}");
}
// --- LESSON END ---
`;
		const text = slashComments(code);
		expect(text).toContain('Explains OWNERSHIP and moving values.');
		expect(text).toContain('Outer doc note on helper.');
		expect(text).toContain('Block comment explaining RAII.');
		expect(text).not.toContain('not a comment');
		expect(text).not.toContain('LESSON START');
		expect(text).not.toContain('LESSON END');
	});

	it('extracts hash comments for TOML and returns empty for plain text', () => {
		expect(extractSourceComments('# Pinned crate\nversion = "1.0"\n', 'toml')).toBe('Pinned crate');
		expect(extractSourceComments('plain text', 'text')).toBe('');
	});
});
