/** @file Tests for the app list. */
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { AppsScreen, findAndSort } from './AppsScreen.jsx';

/**
 * @param {string} name Its name.
 * @param {Partial<import('./AppsScreen.jsx').AppRow>} [more] What differs.
 * @returns {import('./AppsScreen.jsx').AppRow} An app.
 */
const app = (name, more) => ({
  id: name,
  name,
  publisher: 'Example',
  version: '1.0',
  size: { kind: 'known', bytes: 1024 },
  installed: '2026-01-01',
  scope: 'currentUser',
  isRunning: false,
  ...more,
});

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

test('an app that the search hides cannot be uninstalled', async () => {
  const onUninstall = vi.fn();
  render(<AppsScreen apps={apps} hidden={1} onUninstall={onUninstall} onOpenFolder={vi.fn()} />);
  expect(screen.getByText('3 apps, 1 system entry hidden')).toBeVisible();
  await userEvent.click(screen.getByRole('row', { name: /Beta/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall' }));
  expect(onUninstall).toHaveBeenCalledExactlyOnceWith(apps[0]);

  await userEvent.type(screen.getByRole('searchbox'), 'gam');
  expect(screen.queryByRole('button', { name: 'Uninstall' })).toBeNull();
});
