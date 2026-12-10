import { describe, expect, it } from 'vitest';
import {
	trackerAttributes,
	UMAMI_DOMAINS,
	UMAMI_SCRIPT_PATH,
	UMAMI_WEBSITE_ID
} from './analytics.js';

const EXAMPLE_ID = '11111111-2222-4333-8444-555555555555';

describe('trackerAttributes', () => {
	it('is off when the website ID is empty or whitespace', () => {
		expect(trackerAttributes('')).toBeNull();
		expect(trackerAttributes('   ')).toBeNull();
	});

	it('builds same-origin, DNT-respecting attributes for a UUID', () => {
		expect(trackerAttributes(EXAMPLE_ID)).toEqual({
			src: UMAMI_SCRIPT_PATH,
			'data-website-id': EXAMPLE_ID,
			'data-domains': UMAMI_DOMAINS,
			'data-do-not-track': 'true'
		});
	});

	it('rejects a non-UUID website ID', () => {
		expect(() => trackerAttributes('not-a-uuid')).toThrow(/UUID/);
	});

	it('validates the configured UMAMI_WEBSITE_ID', () => {
		const attrs = trackerAttributes();
		expect(attrs === null).toBe(UMAMI_WEBSITE_ID === '');
	});
});
