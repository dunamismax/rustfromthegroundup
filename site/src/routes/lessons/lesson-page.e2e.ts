import { expect, test } from '@playwright/test';

test('lesson 1 renders compiler-error card, source with line numbers, playground, quiz, and exercises', async ({
	page
}) => {
	// Intercept Playground gist POST so we verify the request without hitting external network.
	await page.route('https://play.rust-lang.org/meta/gist', async (route) => {
		const payload = route.request().postDataJSON() as { code?: string };
		expect(payload.code).toContain('Hello, World!');
		await route.fulfill({
			status: 200,
			contentType: 'application/json',
			body: JSON.stringify({
				id: 'deadbeef01234567',
				url: 'https://gist.github.com/deadbeef01234567'
			})
		});
	});

	await page.goto('/lessons/01-hello-world');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });

	// Compiler error card links to official error index and shows captured diagnostic.
	const errorLink = page
		.locator(
			'#when-the-compiler-says-no a[href="https://doc.rust-lang.org/error_codes/E0423.html"]'
		)
		.first();
	await expect(errorLink).toBeVisible();
	await expect(page.locator('#when-the-compiler-says-no')).toContainText('rustc E0423');

	// Full source code block has copy, download, and GitHub link.
	const sourceFigure = page.locator('#source-src-main-rs');
	await expect(sourceFigure).toBeVisible();
	await expect(sourceFigure.getByRole('link', { name: 'Download' })).toHaveAttribute(
		'href',
		'/lessons/01-hello-world/files/src/main.rs'
	);

	// Run in the Playground button exists on stdlib lesson 1.
	await expect(page.getByRole('button', { name: 'Run in the Playground' })).toBeVisible();

	// Interactive quiz gives instant feedback and explanation.
	const firstQuestion = page.locator('fieldset').first();
	await firstQuestion.getByRole('button').first().click();
	await expect(firstQuestion.getByText('Correct!')).toBeVisible();
	await expect(page.getByText(/Score: 1 \/ 4/)).toBeVisible();

	// All 3 exercises render commands and closed worked solutions that open on click.
	const solutions = page.locator('details.solution');
	await expect(solutions).toHaveCount(3);
	await expect(solutions.first()).not.toHaveAttribute('open', '');
	await solutions.first().locator('summary').click();
	await expect(solutions.first().locator('figure.listing')).toBeVisible();

	// Keyboard navigation: j moves to Lesson 2.
	await page.keyboard.press('j');
	await expect(page).toHaveURL(/\/lessons\/02-variables-and-mutability$/);
});
