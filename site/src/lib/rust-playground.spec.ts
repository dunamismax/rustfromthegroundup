import { describe, expect, it, vi } from 'vitest';
import {
	createPlaygroundLink,
	lessonPlaygroundLink,
	PLAYGROUND_GIST_ENDPOINT,
	playgroundUrlForGist
} from './rust-playground.js';

describe('rust-playground', () => {
	it('builds an edition-2024 playground URL from a gist id', () => {
		expect(playgroundUrlForGist('deadbeef1234')).toBe(
			'https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=deadbeef1234'
		);
	});

	it('posts source code to /meta/gist and returns the playground URL', async () => {
		const fetcher = vi.fn<typeof fetch>().mockResolvedValue(
			new Response(JSON.stringify({ id: 'abc123def', url: 'https://gist.github.com/abc123def' }), {
				status: 200,
				headers: { 'content-type': 'application/json' }
			})
		);
		const url = await createPlaygroundLink('fn main() {}', fetcher);
		expect(url).toBe(
			'https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=abc123def'
		);
		expect(fetcher).toHaveBeenCalledWith(
			PLAYGROUND_GIST_ENDPOINT,
			expect.objectContaining({
				method: 'POST',
				body: JSON.stringify({ code: 'fn main() {}' })
			})
		);
	});

	it('fetches the lesson source file first and rejects on invalid gist ids', async () => {
		const fetcher = vi
			.fn<typeof fetch>()
			.mockResolvedValueOnce(new Response('fn main() { println!("hi"); }\n', { status: 200 }))
			.mockResolvedValueOnce(
				new Response(JSON.stringify({ id: 'not-hex!' }), {
					status: 200,
					headers: { 'content-type': 'application/json' }
				})
			);
		await expect(
			lessonPlaygroundLink('/lessons/01-hello-world/files/src/main.rs', fetcher)
		).rejects.toThrow(/gist ID/);
	});
});
