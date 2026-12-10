import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { buildHealthReport, readRevision } from './health.js';

describe('health', () => {
	it('returns ok with the supplied revision', () => {
		expect(buildHealthReport('abc1234')).toEqual({ status: 'ok', revision: 'abc1234' });
	});

	it('reads REVISION from disk and falls back to unknown when missing or blank', () => {
		const dir = mkdtempSync(path.join(tmpdir(), 'rftgu-health-'));
		try {
			const file = path.join(dir, 'REVISION');
			expect(readRevision(file)).toBe('unknown');
			writeFileSync(file, '  \n');
			expect(readRevision(file)).toBe('unknown');
			writeFileSync(file, '9f8e7d6\n');
			expect(readRevision(file)).toBe('9f8e7d6');
		} finally {
			rmSync(dir, { recursive: true, force: true });
		}
	});
});
