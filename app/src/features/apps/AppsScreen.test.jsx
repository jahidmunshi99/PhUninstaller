/** @file Tests for the app list. */
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import detailsExample from '../../../../tests/ipc/app-details.json';
import en from '../../locales/en.json';
import { EMPTY_LIST } from './app-list.js';
import { AppsScreen, findAndSort } from './AppsScreen.jsx';

/**
 * @param {string} name Its name.
 * @param {Partial<import('./app-list.js').AppItem>} [more] What differs.
 * @returns {import('./app-list.js').AppItem} An app.
 */
const app = (name, more) => ({
  id: name,
  name,
  publisher: 'Example',
  version: '1.0',
  size: { kind: 'known', bytes: 1024 },
  installed: '2026-01-01',
  scope: 'currentUser',
  ...more,
});

/** @type {any} */
const details = detailsExample;
const apps = [
  app('Beta', { size: { kind: 'known', bytes: 5 }, version: '1.10' }),
  app('alpha', { size: { kind: 'unknown' }, version: '1.9', publisher: null }),
  app('Gamma', { size: { kind: 'partial', bytes: 9 }, version: null }),
];
/**
 * @param {string} column Column.
 * @param {'ascending' | 'descending'} direction Direction.
 * @returns {string[]} The names in order.
 */
const order = (column, direction) =>
  findAndSort(apps, '', { column, direction }).map(({ name }) => name);

test('unknown values come last in both directions', () => {
  expect(order('name', 'ascending')).toEqual(['alpha', 'Beta', 'Gamma']);
  expect(order('size', 'descending')).toEqual(['Gamma', 'Beta', 'alpha']);
  expect(order('size', 'ascending')).toEqual(['Beta', 'Gamma', 'alpha']);
  expect(order('version', 'ascending')).toEqual(['alpha', 'Beta', 'Gamma']);
});

/**
 * Shows the screen.
 *
 * @param {Partial<import('./app-list.js').AppList>} list What differs from a finished list.
 * @param {Partial<Parameters<typeof AppsScreen>[0]>} [more] Other props.
 * @returns {import('@testing-library/react').RenderResult} The screen.
 */
const show = (list, more) =>
  render(
    <AppsScreen
      list={{ ...EMPTY_LIST, phase: 'ready', apps, hidden: 1, ...list }}
      loadDetails={async (id) => ({ ...details, id, location: `/apps/${id}` })}
      onOpenFolder={async () => null}
      onRefresh={vi.fn()}
      onStop={vi.fn()}
      onUninstall={vi.fn()}
      {...more}
    />,
  );

test('an app that the search hides cannot be uninstalled', async () => {
  const onUninstall = vi.fn();
  show({}, { onUninstall });
  expect(screen.getAllByText('3 applications, 1 system entry hidden')[0]).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: /Beta/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall' }));
  expect(onUninstall).toHaveBeenCalledExactlyOnceWith(apps[0]);

  await userEvent.type(screen.getByRole('searchbox'), 'gam');
  expect(screen.queryByRole('button', { name: 'Uninstall' })).toBeNull();
});

test('the arrow keys choose the next app, and Tab stops at the list once', async () => {
  show({});
  const [first, second] = ['alpha', 'Beta'].map((name) =>
    screen.getByRole('button', { name: new RegExp(`^${name}`) }),
  );
  expect(second).toHaveAttribute('tabindex', '-1');
  await userEvent.click(/** @type {Element} */ (first));
  await userEvent.keyboard('{ArrowDown}');
  expect(second).toHaveFocus();
  expect(second).toHaveAttribute('aria-current', 'true');
  expect(second).toHaveAttribute('tabindex', '0');
  expect(first).toHaveAttribute('tabindex', '-1');
});

test('the selected app shows its folder, and a folder that does not open says so', async () => {
  show({}, { onOpenFolder: () => Promise.reject({ code: 'OPEN_FAILED' }) });
  await userEvent.click(screen.getByRole('button', { name: /Beta/ }));
  expect(await screen.findByText('/apps/Beta')).toBeVisible();
  expect(screen.getByText('Signed by Example Ltd')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Open folder' }));
  expect(await screen.findByRole('alert')).toHaveTextContent('The folder could not be opened');
});

test('a size that is not measured yet is not called unknown', () => {
  show({ phase: 'measuring', measured: 0, apps: [app('New', { size: null })] });
  expect(screen.getByRole('button', { name: /New/ })).toHaveTextContent('Measuring');
  expect(screen.getByRole('button', { name: 'Stop measuring' })).toBeVisible();
});

test('a list with a hole says what is missing', () => {
  show({ failedPlaces: ['storePackages'], unreadable: 2 });
  expect(screen.getByText(en.apps.placeFailed.storePackages)).toBeVisible();
  expect(screen.getByText('2 entries could not be read and are missing here.')).toBeVisible();
});

test('a list that could not be read is not shown as empty', async () => {
  const onRefresh = vi.fn();
  show({ phase: 'failed', problem: 'APPS_UNREADABLE', apps: [] }, { onRefresh });
  expect(screen.getByText(en.apps.failed)).toBeVisible();
  expect(screen.queryByText(en.apps.empty)).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(onRefresh).toHaveBeenCalledOnce();
});
