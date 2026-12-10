import { expect, test } from '@playwright/test';

test('setup guide switches native macOS, Linux, and Windows tabs and persists selection', async ({
	page
}) => {
	await page.goto('/setup');
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Setup guide');

	const linuxTab = page.getByRole('tab', { name: 'Linux' });
	await linuxTab.click();
	await expect(linuxTab).toHaveAttribute('aria-selected', 'true');
	await expect(page.getByRole('tabpanel')).toContainText('sudo apt install build-essential');

	const windowsTab = page.getByRole('tab', { name: 'Windows' });
	await windowsTab.click();
	await expect(windowsTab).toHaveAttribute('aria-selected', 'true');
	await expect(page.getByRole('tabpanel')).toContainText('rustup-init.exe');

	await page.reload();
	await page.locator('html[data-hydrated]').waitFor({ state: 'attached' });
	await expect(page.getByRole('tab', { name: 'Windows' })).toHaveAttribute('aria-selected', 'true');
});
