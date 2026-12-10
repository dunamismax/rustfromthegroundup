// "Run in the Playground": open a standard-library Rust lesson in the official
// Rust Playground (play.rust-lang.org) with Rust 2024 edition selected.
//
// Because full commented lessons are 5-20 KB, passing source directly in the
// `?code=` query string hits HTTP 414 URI Too Long on play.rust-lang.org.
// Instead, the browser fetches the lesson file from this site and POSTs it to
// the Playground's CORS-enabled `/meta/gist` endpoint, then opens the returned
// gist ID with `version=stable&mode=debug&edition=2024`. Nothing is sent until
// the learner clicks the button.

export const PLAYGROUND_ORIGIN = 'https://play.rust-lang.org';
export const PLAYGROUND_GIST_ENDPOINT = `${PLAYGROUND_ORIGIN}/meta/gist`;
export const PLAYGROUND_EDITION = '2024';

/** Total timeout for fetching the local lesson file and creating the gist. */
export const TIMEOUT_MS = 15_000;

export function playgroundUrlForGist(gistId: string): string {
	const params = new URLSearchParams({
		version: 'stable',
		mode: 'debug',
		edition: PLAYGROUND_EDITION,
		gist: gistId
	});
	return `${PLAYGROUND_ORIGIN}/?${params.toString()}`;
}

/** Create a Rust Playground gist for `code` and return the Playground URL. */
export async function createPlaygroundLink(
	code: string,
	fetcher: typeof fetch = fetch,
	signal: AbortSignal = AbortSignal.timeout(TIMEOUT_MS)
): Promise<string> {
	const response = await fetcher(PLAYGROUND_GIST_ENDPOINT, {
		method: 'POST',
		headers: { 'content-type': 'application/json', accept: 'application/json' },
		body: JSON.stringify({ code }),
		signal
	});
	if (!response.ok) throw new Error(`Rust Playground answered ${response.status}`);
	const body: unknown = await response.json();
	const id = typeof body === 'object' && body !== null && 'id' in body ? body.id : undefined;
	if (typeof id !== 'string' || !/^[a-f0-9]+$/i.test(id)) {
		throw new Error('Rust Playground did not return a gist ID');
	}
	return playgroundUrlForGist(id);
}

/** Fetch the lesson file from this site, then open it in the Rust Playground. */
export async function lessonPlaygroundLink(
	fileHref: string,
	fetcher: typeof fetch = fetch,
	timeoutMs = TIMEOUT_MS
): Promise<string> {
	const signal = AbortSignal.timeout(timeoutMs);
	const response = await fetcher(fileHref, { signal });
	if (!response.ok) throw new Error(`${fileHref} answered ${response.status}`);
	return createPlaygroundLink(await response.text(), fetcher, signal);
}
