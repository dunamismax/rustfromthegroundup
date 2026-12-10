import { json } from '@sveltejs/kit';
import { buildHealthReport, readRevision } from '#lib/server/health.js';
import type { RequestHandler } from './$types';

// Never prerendered: Caddy and deploy candidate checks hit this live.
export const prerender = false;

// Read once: a release never changes after it is created.
const revision = readRevision();

export const GET: RequestHandler = () =>
	json(buildHealthReport(revision), {
		status: 200,
		headers: { 'cache-control': 'no-store' }
	});
