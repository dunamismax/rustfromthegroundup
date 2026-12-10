import { expect, test } from '@playwright/test';

test('marks lessons complete, tracks continue card, and transfers progress via export/import code', async ({
	page
}) => {
	await page.goto('/lessons/01-hello-world');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await page.getByRole('button', { name: 'Mark complete' }).click();
	await expect(page.getByRole('button', { name: 'Mark as not complete' })).toBeVisible();

	await page.goto('/lessons');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await expect(page.getByRole('progressbar', { name: 'Your progress' })).toBeVisible();
	await expect(page.getByText('Up next')).toBeVisible();
	await expect(page.getByText('Lesson 2: Variables and Mutability')).toBeVisible();

	// Export transfer code.
	await page.getByText('Move progress between devices').click();
	const exportCode = await page.locator('#progress-export-code').inputValue();
	expect(exportCode.startsWith('RFTGU1:')).toBe(true);

	// Clear browser storage to simulate a second device, reload, and import the code.
	await page.evaluate(() => localStorage.clear());
	await page.reload();
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await expect(page.getByRole('progressbar', { name: 'Your progress' })).toHaveCount(0);

	await page.getByText('Move progress between devices').click();
	await page.locator('#progress-import-code').fill(exportCode);
	await page.getByRole('button', { name: 'Import progress' }).click();
	await expect(page.getByText(/Progress merged — you now have 1 completed lesson/)).toBeVisible();
	await expect(page.getByRole('progressbar', { name: 'Your progress' })).toBeVisible();
});
