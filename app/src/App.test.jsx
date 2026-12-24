/** @file Tests for the window without a real engine. */
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test } from 'vitest';
import info from '../../tests/ipc/app-info.json';
import plan from '../../tests/ipc/plan.json';
import rows from '../../tests/ipc/app-rows.json';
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

/**
 * Stands in for the engine.
 *
 * @param {Record<string, (input: any) => unknown>} more Commands that differ.
 * @returns {void}
 */
const mockEngine = (more) =>
  mockIPC((command, input) => {
    if (more[command]) return more[command](input);
    if (command === 'app_info') return info;
    if (command === 'settings_get') return { theme: 'system' };
    return null;
  });

test('the apps are read at the start and again on demand', async () => {
  let scans = 0;
  mockEngine({
    job_start: ({ feature, events }) => {
      expect(feature).toBe('apps');
      scans += 1;
      events.onmessage({ type: 'partial', rows });
      events.onmessage({ type: 'done', outcome: 'finished' });
      return `job-${scans}`;
    },
  });
  render(<App />);
  expect(await screen.findByRole('row', { name: /Example/ })).toHaveTextContent('100 B');
  await userEvent.click(screen.getByRole('button', { name: 'Settings' }));
  await userEvent.click(screen.getByRole('button', { name: 'Applications' }));
  expect(screen.getByRole('row', { name: /Example/ })).toBeVisible();
  expect(scans).toBe(1);
  await userEvent.click(screen.getByRole('button', { name: 'Read again' }));
  expect(await screen.findByRole('row', { name: /Example/ })).toHaveTextContent('100 B');
  expect(scans).toBe(2);
});

test('measuring can be stopped', async () => {
  /** @type {any} */
  let channel;
  mockEngine({
    job_start: ({ events }) => {
      channel = events;
      events.onmessage({ type: 'partial', rows: rows.slice(0, 1) });
      return 'job-1';
    },
    job_cancel: ({ jobId }) => {
      expect(jobId).toBe('job-1');
      channel.onmessage({ type: 'done', outcome: 'cancelled' });
      return null;
    },
  });
  render(<App />);
  await screen.findByRole('row', { name: /Example/ });
  await userEvent.click(screen.getByRole('button', { name: 'Stop measuring' }));
  expect(await screen.findByRole('button', { name: 'Read again' })).toBeVisible();
  expect(screen.getByRole('row', { name: /Example/ })).toHaveTextContent('Unknown');
});

test('a scan that does not start says why', async () => {
  mockEngine({
    job_start: () => Promise.reject({ code: 'APPS_UNREADABLE', detail: '' }),
  });
  render(<App />);
  expect(await screen.findByText(en.problem.APPS_UNREADABLE)).toBeVisible();
});

test('Full Disk Access is explained only where it exists', async () => {
  let fullDiskAccess = 'notNeeded';
  /** @type {unknown[]} */
  const opened = [];
  mockEngine({
    system_access: () => ({ fullDiskAccess }),
    system_open: (input) => {
      opened.push(input);
      return null;
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Settings' }));
  expect(screen.queryByText(en.settings.access.title)).toBeNull();
  fullDiskAccess = 'missing';
  window.dispatchEvent(new Event('focus'));
  await userEvent.click(await screen.findByRole('button', { name: en.settings.access.open }));
  expect(opened).toEqual([{ page: 'fullDiskAccess' }]);
  fullDiskAccess = 'granted';
  window.dispatchEvent(new Event('focus'));
  expect(await screen.findByText(en.settings.access.granted)).toBeVisible();
  expect(screen.queryByRole('button', { name: en.settings.access.open })).toBeNull();
});

/** @type {(input: any) => string} A scan that finds one app and ends. */
const oneApp = ({ events }) => {
  events.onmessage({ type: 'partial', rows });
  events.onmessage({ type: 'done', outcome: 'finished' });
  return 'scan';
};

test('the preview of a removal asks with ids, shows sizes when they come, and stops when left', async () => {
  /** @type {any} */
  let channel;
  /** @type {unknown[]} */
  const stopped = [];
  const [item] = plan.items;
  mockEngine({
    job_start: oneApp,
    apps_details: () => Promise.reject({ code: 'APP_NOT_FOUND', detail: '' }),
    plan_create: ({ appId }) => {
      expect(appId).toBe(rows[0]?.id);
      return plan;
    },
    plan_measure: ({ planId, events }) => {
      expect(planId).toBe(plan.id);
      channel = events;
      return 'measure';
    },
    job_cancel: ({ jobId }) => {
      stopped.push(jobId);
      return null;
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('row', { name: /Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Preview removal' }));
  expect(await screen.findByText(en.review.preview)).toBeVisible();
  expect(screen.getByText('1 item selected, measuring sizes')).toBeVisible();
  channel.onmessage({
    type: 'partial',
    rows: [{ id: item?.id, size: { kind: 'known', bytes: 2048 } }],
  });
  expect(await screen.findByText('1 item selected, 2 KB')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Close' }));
  expect(await screen.findByRole('row', { name: /Example/ })).toBeVisible();
  expect(stopped).toContain('measure');
});

test('without a plan the preview says why and can be tried again', async () => {
  let isBroken = true;
  mockEngine({
    job_start: oneApp,
    apps_details: () => Promise.reject({ code: 'APP_NOT_FOUND', detail: '' }),
    plan_create: () =>
      isBroken ? Promise.reject({ code: 'PLACES_UNKNOWN', detail: '' }) : { ...plan, items: [] },
    plan_measure: ({ events }) => {
      events.onmessage({ type: 'done', outcome: 'finished' });
      return 'measure';
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('row', { name: /Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Preview removal' }));
  expect(await screen.findByRole('alert')).toHaveTextContent(en.problem.PLACES_UNKNOWN);
  isBroken = false;
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByText(en.review.nothing)).toBeVisible();
});
