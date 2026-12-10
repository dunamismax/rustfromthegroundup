import { describe, expect, it } from 'vitest';
import { MemoryStorage } from './memory-storage.js';
import {
	continueSlug,
	decodeProgressCode,
	EMPTY_PROGRESS,
	encodeProgressCode,
	localStorageBackend,
	markComplete,
	markIncomplete,
	mergeProgress,
	parseSnapshot,
	progressFor,
	recordView,
	STORAGE_KEY
} from './progress.js';

const NOW = new Date('2026-12-10T12:00:00Z');
const LATER = new Date('2026-12-11T12:00:00Z');

describe('progress state', () => {
	it('marks lessons complete and incomplete and records views', () => {
		let snap = markComplete(EMPTY_PROGRESS, '01-hello-world', NOW);
		snap = recordView(snap, '02-variables-and-mutability', LATER);
		expect(snap.completed['01-hello-world']).toBe(NOW.toISOString());
		expect(snap.lastViewed).toEqual({
			slug: '02-variables-and-mutability',
			at: LATER.toISOString()
		});
		expect(
			continueSlug(snap, ['01-hello-world', '02-variables-and-mutability', '03-numbers-and-types'])
		).toBe('02-variables-and-mutability');

		snap = markComplete(snap, '02-variables-and-mutability', LATER);
		expect(
			continueSlug(snap, ['01-hello-world', '02-variables-and-mutability', '03-numbers-and-types'])
		).toBe('03-numbers-and-types');

		snap = markIncomplete(snap, '01-hello-world');
		expect(progressFor(snap, ['01-hello-world', '02-variables-and-mutability'])).toEqual({
			done: 1,
			total: 2,
			percent: 50
		});
	});

	it('round-trips export/import transfer codes and rejects malformed codes', () => {
		let snap = markComplete(EMPTY_PROGRESS, '01-hello-world', NOW);
		snap = markComplete(snap, '11-ownership-and-moves', LATER);
		snap = recordView(snap, '12-borrowing', LATER);

		const code = encodeProgressCode(snap);
		expect(code.startsWith('RFTGU1:')).toBe(true);
		expect(decodeProgressCode(`  ${code}\n`)).toEqual(snap);

		expect(decodeProgressCode('')).toBeNull();
		expect(decodeProgressCode('WRONG:abc')).toBeNull();
		expect(decodeProgressCode('RFTGU1:!!!')).toBeNull();
		expect(decodeProgressCode('RFTGU1:bm90LWpzb24')).toBeNull();
	});

	it('merges progress from two devices without losing completed lessons', () => {
		const a = recordView(
			markComplete(EMPTY_PROGRESS, '01-hello-world', NOW),
			'01-hello-world',
			NOW
		);
		const b = recordView(
			markComplete(EMPTY_PROGRESS, '02-variables-and-mutability', LATER),
			'02-variables-and-mutability',
			LATER
		);
		const merged = mergeProgress(a, b);
		expect(Object.keys(merged.completed).sort()).toEqual([
			'01-hello-world',
			'02-variables-and-mutability'
		]);
		expect(merged.lastViewed?.slug).toBe('02-variables-and-mutability');
	});

	it('persists snapshots in localStorage and drops malformed JSON safely', () => {
		const storage = new MemoryStorage();
		const backend = localStorageBackend(storage);
		const snap = markComplete(EMPTY_PROGRESS, '01-hello-world', NOW);
		backend.write(snap);
		expect(storage.getItem(STORAGE_KEY)).toBeTruthy();
		expect(backend.read()).toEqual(snap);
		expect(parseSnapshot('{bad json')).toEqual(EMPTY_PROGRESS);
	});
});
