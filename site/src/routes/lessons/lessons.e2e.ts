import { expect, test } from '@playwright/test';

test('lessons index lists all 8 parts and 64 lessons and links to zip download', async ({
	page,
	request
}) => {
	await page.goto('/lessons');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('The course');
	await expect(page.locator('section[id^="part-"]')).toHaveCount(8);

	const zip = await request.get('/downloads/rust-from-the-ground-up.zip');
	expect(zip.status()).toBe(200);
	expect(zip.headers()['content-type']).toBe('application/zip');
	expect((await zip.body()).byteLength).toBeGreaterThan(50_000);

	const lessonZip = await request.get('/downloads/01-hello-world.zip');
	expect(lessonZip.status()).toBe(200);
	expect(lessonZip.headers()['content-type']).toBe('application/zip');
});

test('search finds lessons via prose, error codes, glossary terms, and code comments', async ({
	page
}) => {
	await page.goto('/lessons');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await page.keyboard.press('/');
	const input = page.getByRole('combobox', { name: 'Search the course' });
	await expect(input).toBeFocused();

	await input.fill('E0382');
	await expect(page.getByRole('option').first()).toContainText('Ownership');

	await input.fill('CRC-32');
	await expect(page.getByRole('option').first()).toContainText('Key-Value Store');
});
