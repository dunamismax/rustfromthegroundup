import { readFileSync } from 'node:fs';

export interface HealthReport {
	status: 'ok';
	revision: string;
}

/**
 * The commit this release was built from: the `REVISION` file the deploy
 * writes at the top of the release directory (the server's working
 * directory), or `unknown` when there is none, as in development.
 */
export function readRevision(file = 'REVISION'): string {
	try {
		return readFileSync(file, 'utf8').trim() || 'unknown';
	} catch {
		return 'unknown';
	}
}

export function buildHealthReport(revision: string): HealthReport {
	return { status: 'ok', revision };
}
