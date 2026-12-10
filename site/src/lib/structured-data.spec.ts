import { describe, expect, it } from 'vitest';
import { courseJsonLd, jsonLdScript, lessonJsonLd } from './structured-data.js';

describe('structured data', () => {
	it('builds Course JSON-LD for Rust From The Ground Up', () => {
		const data = courseJsonLd(64);
		expect(data['@type']).toBe('Course');
		expect(data.teaches).toBe('The Rust programming language');
		expect(data.numberOfLessons).toBe(64);
		expect(data.url).toBe('https://rustfromthegroundup.com/');
	});

	it('builds LearningResource and BreadcrumbList JSON-LD for a lesson', () => {
		const [resource, breadcrumbs] = lessonJsonLd({
			number: 11,
			slug: '11-ownership-and-moves',
			title: 'Ownership and Moves',
			description: 'The three ownership rules and moves.',
			part: { number: 2, title: 'Ownership' }
		});
		expect(resource['@type']).toBe('LearningResource');
		expect(resource.url).toBe('https://rustfromthegroundup.com/lessons/11-ownership-and-moves');
		expect(breadcrumbs['@type']).toBe('BreadcrumbList');
	});

	it('escapes < inside script tags', () => {
		expect(jsonLdScript({ note: '</script>' })).not.toContain('</script></script>');
	});
});
