/** @file Tests for the window without a real engine. */
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test } from 'vitest';
import info from '../../tests/ipc/app-info.json';
import { App } from './App.jsx';
import en from './locales/en.json';
import { features } from './features/index.js';

afterEach(clearMocks);

test('the side bar has the features of the engine in the same order', () => {
  expect(features.map(({ id }) => id)).toEqual(info.features.map(({ id }) => id));
});

test('a feature that is not built says when it comes', async () => {
  mockIPC((command) => (command === 'app_info' ? info : { theme: 'system' }));
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'History' }));
  expect(screen.getByText(en.planned.history)).toBeVisible();
  expect(screen.getByText('It is planned for Phase 4.')).toBeVisible();
});

test('the engine only gets the settings it knows', async () => {
  /** @type {unknown[]} */
  const calls = [];
  mockIPC((command, input) => {
    if (command === 'app_info') return info;
    if (command === 'settings_set') calls.push(input);
    return { theme: calls.length > 0 ? 'dark' : 'system' };
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Settings' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Dark' }));
  expect(calls).toEqual([{ settings: { theme: 'dark' } }]);
  expect(screen.getByRole('radio', { name: 'Dark' })).toBeChecked();
});

test('an answer in the wrong form is a problem and not shown', async () => {
  mockIPC(() => ({ version: 1 }));
  render(<App />);
  expect(await screen.findByText(en.broken.title)).toBeVisible();
});
