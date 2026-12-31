/** @file The window of the app, with a stand-in for the engine. */
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

const details = JSON.parse(readFileSync('../tests/ipc/app-details.json', 'utf8'));
const plan = JSON.parse(readFileSync('../tests/ipc/plan.json', 'utf8'));
const removalRows = JSON.parse(readFileSync('../tests/ipc/removal-rows.json', 'utf8'));
const history = JSON.parse(readFileSync('../tests/ipc/history.json', 'utf8'));
const foundRows = JSON.parse(readFileSync('../tests/ipc/found-rows.json', 'utf8')).map(
  (/** @type {any} */ row, /** @type {number} */ index) =>
    row.items
      ? { ...row, items: row.items.map((/** @type {object} */ it) => ({ ...it, id: `${index}` })) }
      : row,
);
const startupRows = JSON.parse(readFileSync('../tests/ipc/startup-rows.json', 'utf8'));
const updateRows = JSON.parse(readFileSync('../tests/ipc/update-rows.json', 'utf8'));
const info = JSON.parse(readFileSync('../tests/ipc/app-info.json', 'utf8'));

/**
 * Opens the app. The stand-in answers like the engine and keeps the settings until the page closes.
 *
 * @param {import('@playwright/test').Page} page The page.
 * @param {string[]} [failing] Commands that end with an error.
 * @param {number} [count] How many apps are installed.
 */
async function open(page, failing = [], count = 20) {
  await page.addInitScript(
    ([answer, appDetails, removal, broken, length, happened, past, found, startup, updates]) => {
      let settings = { theme: 'system', isExpert: false, checksForUpdates: false };
      /** @type {((message: unknown) => void)[]} */
      const callbacks = [];
      /** @type {Record<string, (input: any) => unknown>} */
      const commands = {
        app_info: () => answer,
        settings_get: () => settings,
        settings_set: (input) => (settings = input.settings),
        job_start: ({ feature, events }) => {
          if (feature !== 'apps') {
            const last = { type: 'done', outcome: 'finished' };
            const rows = { startup, updates }[/** @type {string} */ (feature)] ?? found;
            [{ type: 'partial', rows }, last].forEach((message, index) =>
              callbacks[events.id]?.({ index, message }),
            );
            return 'scan';
          }
          const rows = Array.from({ length }, (_, index) => ({
            type: 'app',
            id: `app-${index}`,
            name: `Example ${index}`,
            publisher: index % 2 ? 'A publisher with quite a long name, Limited' : null,
            version: '1.0',
            installed: '2026-12-24',
            scope: 'allUsers',
          }));
          const messages = [
            { type: 'partial', rows },
            {
              type: 'partial',
              rows: [{ type: 'place', place: 'storePackages', hidden: 3, unreadable: 1 }],
            },
            ...rows.map(({ id }, index) => ({
              type: 'partial',
              rows: [{ type: 'update', id, size: { kind: 'known', bytes: index * 1e6 } }],
            })),
            { type: 'done', outcome: 'finished' },
          ];
          messages.forEach((message, index) => callbacks[events.id]?.({ index, message }));
          return 'job';
        },
        apps_details: ({ appId }) => ({
          ...appDetails,
          id: appId,
          location: `C:\\Program Files\\${'A long folder name '.repeat(8)}`,
        }),
        apps_show_folder: () => null,
        plan_create: () => removal,
        plan_choose: ({ feature }) => ({ ...removal, about: feature, uninstaller: null }),
        plan_measure: () => 'measure',
        plan_execute: ({ events }) => {
          const first = { type: 'partial', rows: happened.slice(0, 1) };
          callbacks[events.id]?.({ index: 0, message: first });
          Object.assign(window, {
            finish: () => {
              const rest = { type: 'partial', rows: happened.slice(1) };
              callbacks[events.id]?.({ index: 1, message: rest });
              const last = { type: 'done', outcome: 'finished' };
              callbacks[events.id]?.({ index: 2, message: last });
            },
          });
          return 'removal';
        },
        startup_set: ({ isOn }) => ({ state: isOn ? 'on' : 'off', left: null }),
        own_update: () => ({ newest: '2.0.0', isNewer: true }),
        history_list: () => past,
        job_cancel: () => null,
        system_access: () => ({ fullDiskAccess: 'missing' }),
      };
      Object.assign(window, {
        __TAURI_INTERNALS__: {
          transformCallback: (/** @type {any} */ callback) => callbacks.push(callback) - 1,
          unregisterCallback: () => {},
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
    },
    /** @type {const} */ ([
      info,
      details,
      plan,
      failing,
      count,
      removalRows,
      history,
      foundRows,
      startupRows,
      updateRows,
    ]),
  );
  await page.goto('http://localhost:4173');
}

test('every screen opens and can be used by everyone', async ({ page }) => {
  await open(page);
  for (const scheme of /** @type {const} */ (['light', 'dark'])) {
    await page.emulateMedia({ colorScheme: scheme });
    for (const name of await page.getByRole('navigation').getByRole('button').allInnerTexts()) {
      await page.getByRole('button', { name, exact: true }).click();
      await expect(page.getByRole('heading', { name, exact: true }).first()).toBeVisible();
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
      if (name === 'Settings') await page.getByRole('button', { name: 'Done' }).click();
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
  await page.getByRole('button', { name: /^Example 0/ }).click();
  await expect(page.getByRole('button', { name: 'Uninstall', exact: true })).toBeInViewport({
    ratio: 1,
  });
  await page.getByRole('button', { name: 'Open folder' }).scrollIntoViewIfNeeded();
  await expect(page.getByRole('button', { name: 'Open folder' })).toBeInViewport({ ratio: 1 });
  await page.getByText('Signed by Example Ltd').scrollIntoViewIfNeeded();
  await expect(page.getByText('Signed by Example Ltd')).toBeInViewport({ ratio: 1 });
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('radio')).toHaveCount(3);
  await expect(page.getByRole('button', { name: 'Done' })).toBeInViewport({ ratio: 1 });
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);
});

test('a long list can be searched and sorted', async ({ page }) => {
  await open(page, [], 300);
  await expect(page.getByText('300 applications, 3 system entries hidden').first()).toBeVisible();
  const apps = page.getByRole('list', { name: 'Applications' }).getByRole('button');
  await page.getByRole('combobox', { name: 'Sort by' }).selectOption('Size');
  await expect(apps.first()).toContainText('Example 299');
  // Not all are drawn at once, and more come before the end is reached.
  expect(await apps.count()).toBeLessThan(300);
  await expect(async () => {
    await apps.last().scrollIntoViewIfNeeded();
    expect(await apps.count()).toBe(300);
  }).toPass();
  await page.getByRole('searchbox').fill('example 42');
  await expect(apps).toHaveCount(1);
});

test('a removal can be followed by everyone in the smallest window', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 560 });
  await open(page);
  const heading = page.getByRole('heading', { level: 1 });
  const expectAccessible = async () =>
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.getByRole('button', { name: /^Example 0/ }).click();
  await page.getByRole('button', { name: 'Uninstall', exact: true }).click();
  await expect(heading).toBeFocused();
  await expectAccessible();
  await page.getByRole('button', { name: 'Uninstall and move' }).click();
  await expect(page.getByText('The uninstaller of Example 0 is running')).toBeVisible();
  await expectAccessible();
  await page.evaluate('finish()');
  await expect(heading).toBeFocused();
  await expect(heading).toContainText('1 item was left in place');
  await expectAccessible();
  await page.getByRole('button', { name: 'Open History' }).click();
  await page
    .getByRole('list')
    .last()
    .getByRole('button', { name: /Example/ })
    .click();
  await page.getByRole('button', { name: 'Delete permanently' }).click();
  await expect(page.getByRole('button', { name: 'Yes, delete permanently' })).toBeVisible();
  await expectAccessible();
});

for (const { screen, look } of [
  { screen: 'Remaining Files', look: 'Look for remaining files' },
  { screen: 'Cleanup', look: 'Look for files to clear' },
  { screen: 'Extensions', look: 'Look for extensions' },
]) {
  test(`${screen} can be used by everyone in the smallest window`, async ({ page }) => {
    await page.setViewportSize({ width: 800, height: 560 });
    await open(page);
    const heading = page.getByRole('heading', { level: 1 });
    const expectAccessible = async () =>
      expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    await page.getByRole('button', { name: screen, exact: true }).click();
    await page.getByRole('button', { name: look }).click();
    const review = page.getByRole('button', { name: 'Remove', exact: true });
    await expect(review).toBeDisabled();
    await expect(review).toBeInViewport({ ratio: 1 });
    await expectAccessible();
    if (screen !== 'Remaining Files') {
      await page.getByRole('button', { name: /^App caches/ }).click();
      await expectAccessible();
    }
    await page.getByRole('checkbox', { name: 'Everything of App caches' }).focus();
    await page.keyboard.press('Space');
    await expect(page.locator('footer').getByText('1 item selected')).toBeVisible();
    await review.click();
    await expect(heading).toBeFocused();
    await expectAccessible();
    await page.getByRole('button', { name: 'Move items' }).click();
    await page.evaluate('finish()');
    await expect(heading).toContainText('1 item was left in place');
    await expectAccessible();
    await page.getByRole('button', { name: 'Done' }).click();
    await expect(page.getByRole('button', { name: look })).toBeVisible();
  });
}

test('startup items can be switched with the keyboard in the smallest window', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 560 });
  await open(page);
  await page.getByRole('button', { name: 'Startup Programs' }).click();
  const chat = page.getByRole('switch', { name: 'Start Tidal Chat by itself' });
  await expect(chat).toBeChecked();
  await expect(page.locator('li').filter({ has: chat })).toBeInViewport({ ratio: 1 });
  await chat.focus();
  await page.keyboard.press('Space');
  await expect(chat).not.toBeChecked();
  await expect(chat).toBeFocused();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

test('newer versions can be read by everyone in the smallest window', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 560 });
  await open(page);
  await page.getByRole('button', { name: 'Updates' }).click();
  await page.getByRole('button', { name: 'Look for newer versions' }).click();
  await page.getByRole('button', { name: /^Harbor Notes/ }).click();
  await expect(page.getByRole('button', { name: 'Open page of Harbor Notes' })).toBeInViewport({
    ratio: 1,
  });
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByRole('switch', { name: 'Check for a new version automatically' }).focus();
  await page.keyboard.press('Space');
  await expect(page.getByText('Version 2.0.0 is out.')).toBeVisible();
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('button', { name: 'Applications' }).click();
  await expect(page.getByText('Version 2.0.0 is out.')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Update now' })).toBeInViewport({ ratio: 1 });
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});
