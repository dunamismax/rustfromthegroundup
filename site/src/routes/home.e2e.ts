import { expect, test } from '@playwright/test';

test('home page renders the 64-lesson Rust course and independence notice', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(
		'Learn Rust from the ground up.'
	);
	await expect(page.getByText('64 small, runnable programs')).toBeVisible();
	await expect(page.getByText('cargo run -p l01-hello-world')).toBeVisible();
	await expect(page.locator('footer')).toContainText(
		'not affiliated with or endorsed by the Rust Foundation'
	);
	await expect(page.getByRole('link', { name: 'The Toolsmith Path' })).toBeVisible();
});

test('/healthz responds 200 ok with no-store', async ({ request }) => {
	const response = await request.get('/healthz');
	expect(response.status()).toBe(200);
	expect(response.headers()['cache-control']).toBe('no-store');
	const body = (await response.json()) as { status: string; revision: string };
	expect(body.status).toBe('ok');
	expect(typeof body.revision).toBe('string');
});

test('sitemap.xml lists all 64 lessons and core pages', async ({ request }) => {
	const response = await request.get('/sitemap.xml');
	expect(response.status()).toBe(200);
	const xml = await response.text();
	expect(xml).toContain('https://rustfromthegroundup.com/lessons/01-hello-world');
	expect(xml).toContain('https://rustfromthegroundup.com/lessons/64-capstone-key-value-store');
	expect(xml).toContain('https://rustfromthegroundup.com/setup');
	expect(xml).toContain('https://rustfromthegroundup.com/glossary');
});
