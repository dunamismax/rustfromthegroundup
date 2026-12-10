import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

// Automated WCAG 2.2 AA checks (axe-core) on each kind of page, in both
// themes. They catch contrast, labelling and structure problems.
const pages = [
	'/',
	'/lessons',
	'/parts/2',
	'/lessons/01-hello-world',
	'/lessons/11-ownership-and-moves',
	'/lessons/64-capstone-key-value-store',
	'/setup',
	'/glossary',
	'/about',
	'/privacy',
	'/no-such-page'
];

for (const theme of ['light', 'dark'] as const) {
	for (const path of pages) {
		test(`${path} has no detectable WCAG 2.2 AA violations (${theme})`, async ({ page }) => {
			await page.emulateMedia({ colorScheme: theme });
			await page.goto(path);
			await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
			const results = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
				.analyze();
			expect(
				results.violations.map((violation) => ({
					id: violation.id,
					help: violation.help,
					targets: violation.nodes.slice(0, 5).map((node) => node.target.join(' '))
				}))
			).toEqual([]);
		});
	}
}

test('the search dialog with results has no detectable WCAG 2.2 AA violations', async ({
	page
}) => {
	await page.goto('/');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await page.getByRole('button', { name: 'Search the course' }).click();
	await page.getByRole('combobox', { name: 'Search the course' }).fill('ownership');
	await expect(page.getByRole('option').first()).toBeVisible();
	const results = await new AxeBuilder({ page })
		.include('dialog')
		.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
		.analyze();
	expect(results.violations.map((violation) => violation.id)).toEqual([]);
});

test('a lesson with answered quiz and open solutions has no WCAG 2.2 AA violations', async ({
	page
}) => {
	for (const theme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme: theme });
		await page.goto('/lessons/01-hello-world');
		await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
		await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
		// Answer first two quiz questions (one correct, one incorrect) to check feedback contrast.
		const fieldsets = page.locator('fieldset');
		await fieldsets.nth(0).getByRole('button').nth(0).click();
		await fieldsets.nth(1).getByRole('button').nth(0).click();
		for (const summary of await page.locator('details.solution > summary').all()) {
			await summary.click();
		}
		await expect(page.locator('details.solution figure.listing')).toHaveCount(3);
		const results = await new AxeBuilder({ page })
			.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
			.analyze();
		expect(
			results.violations.map((violation) => ({
				id: violation.id,
				targets: violation.nodes.slice(0, 5).map((node) => node.target.join(' '))
			})),
			theme
		).toEqual([]);
	}
});

test('a lesson marked complete has no detectable WCAG 2.2 AA violations', async ({ page }) => {
	await page.goto('/lessons/02-variables-and-mutability');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await page.getByRole('button', { name: 'Mark complete' }).click();
	for (const theme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme: theme });
		await page.goto('/lessons');
		await expect(page.getByRole('progressbar', { name: 'Your progress' })).toBeVisible();
		const results = await new AxeBuilder({ page })
			.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
			.analyze();
		expect(
			results.violations.map((violation) => ({
				id: violation.id,
				nodes: violation.nodes.map(
					(node) => `${node.target.join(' ')}: ${node.failureSummary ?? ''}`
				)
			})),
			theme
		).toEqual([]);
	}
});
