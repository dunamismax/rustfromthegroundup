import MiniSearch from 'minisearch';
import { describe, expect, it } from 'vitest';
import { INDEX_OPTIONS, QUERY_OPTIONS, type SearchDocument } from './search.js';

const docs: SearchDocument[] = [
	{
		id: '/lessons/11-ownership-and-moves',
		path: '/lessons/11-ownership-and-moves',
		context: 'Lesson 11: Ownership and Moves',
		title: 'Ownership and Moves',
		pageTitle: 'Ownership and Moves',
		heading: '',
		text: 'Each value in Rust has a single owner.',
		excerpt: 'Each value in Rust has a single owner.'
	},
	{
		id: '/lessons/12-borrowing#references',
		path: '/lessons/12-borrowing',
		context: 'Lesson 12: Borrowing',
		title: '',
		pageTitle: 'Borrowing',
		heading: 'References',
		text: 'Borrowing creates a reference without moving ownership.',
		excerpt: 'Borrowing creates a reference without moving ownership.'
	}
];

describe('search', () => {
	it('finds sections by prefix after a JSON round trip', () => {
		const built = new MiniSearch(INDEX_OPTIONS);
		built.addAll(docs);
		const loaded = MiniSearch.loadJSON<SearchDocument>(JSON.stringify(built), INDEX_OPTIONS);
		const results = loaded.search('borrow', QUERY_OPTIONS);
		expect(results[0]).toMatchObject({
			id: '/lessons/12-borrowing#references',
			heading: 'References',
			context: 'Lesson 12: Borrowing'
		});
		expect(loaded.search('single owner', QUERY_OPTIONS).map((r) => String(r.id))).toEqual([
			'/lessons/11-ownership-and-moves'
		]);
	});
});
