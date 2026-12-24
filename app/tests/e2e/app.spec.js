/** @file The window of the app, with a stand-in for the engine. */
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

const info = JSON.parse(readFileSync('../tests/ipc/app-info.json', 'utf8'));

/**
 * Opens the app. The stand-in answers like the engine and keeps the settings until the page closes.
 *
 * @param {import('@playwright/test').Page} page The page.
 * @param {string[]} [failing] Commands that end with an error.
 */
async function open(page, failing = []) {
  await page.addInitScript(([answer, broken]) => {
    let settings = { theme: 'system' };
    /** @type {Record<string, (input: any) => unknown>} */
    const commands = {
      app_info: () => answer,
      settings_get: () => settings,
      settings_set: (input) => (settings = input.settings),
    };
    Object.assign(window, {
      __TAURI_INTERNALS__: {
        invoke: async (/** @type {string} */ command, /** @type {unknown} */ input) => {
          if (broken.includes(command)) {
            throw {
              code: command === 'settings_set' ? 'SETTINGS_NOT_SAVED' : 'INTERNAL',
              detail: '',
            };
          }
          return commands[command]?.(input);
        },
      },
    });
  }, /** @type {const} */ ([info, failing]));
  await page.goto('http://localhost:4173');
}

test('every screen opens and can be used by everyone', async ({ page }) => {
  await open(page);
  for (const scheme of /** @type {const} */ (['light', 'dark'])) {
    await page.emulateMedia({ colorScheme: scheme });
    for (const name of await page.getByRole('navigation').getByRole('button').allInnerTexts()) {
      await page.getByRole('button', { name, exact: true }).click();
      await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    }
  }
});

test('the theme changes at once', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByText('Dark', { exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.getByRole('radio', { name: 'Dark' })).toBeChecked();
});

test('a setting that cannot be saved says so', async ({ page }) => {
  await open(page, ['settings_set']);
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByText('Dark', { exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('could not be saved');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(page.getByRole('radio', { name: 'Same as the system' })).toBeChecked();
});

test('without an engine the window says so', async ({ page }) => {
  await open(page, ['app_info']);
  await expect(page.getByRole('heading')).toHaveText('PhUninstaller could not start fully');
  await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
});

test('the smallest window shows everything', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 560 });
  await open(page);
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('radio')).toHaveCount(3);
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);
});
