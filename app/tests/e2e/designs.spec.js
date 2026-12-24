/** @file Goes through the four designed screens. */
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

/**
 * @param {import('@playwright/test').Page} page The page.
 * @returns {Promise<void>} Fails the test if somebody could not use the page.
 */
const expectAccessible = async (page) =>
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

for (const system of /** @type {const} */ (['windows', 'macos'])) {
  for (const theme of /** @type {const} */ (['light', 'dark'])) {
    test(`from the list to put back, ${system}, ${theme}`, async ({ page }) => {
      await page.goto(`http://localhost:1430/designs/?system=${system}&theme=${theme}`);
      await page.getByRole('row', { name: 'Harbor Notes' }).click();
      await expectAccessible(page);
      await page.getByRole('button', { name: 'Uninstall', exact: true }).click();

      await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(page.getByRole('heading', { level: 1 })).toHaveText('Remove Harbor Notes?');
      await page.getByRole('button', { name: 'Show', exact: true }).click();
      await expectAccessible(page);

      const confirm = system === 'windows' ? 'Uninstall and move' : 'Move to Trash';
      await page.getByRole('button', { name: confirm }).click();
      await expect(page.getByRole('heading', { level: 1 })).toContainText('was removed');
      await expectAccessible(page);

      await page.getByRole('button', { name: 'Open History' }).click();
      await expectAccessible(page);
      await page.getByRole('button', { name: 'Put all back' }).first().click();
      await expect(
        page.getByRole('listitem').filter({ hasText: 'Harbor Notes' }).first(),
      ).toContainText('Back in place');
      await expect(page.getByRole('button', { name: 'Put all back' })).toHaveCount(0);
    });
  }
}
