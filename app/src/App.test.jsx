/** @file Tests for the window without a real engine. */
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { act, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test } from 'vitest';
import info from '../../tests/ipc/app-info.json';
import plan from '../../tests/ipc/plan.json';
import history from '../../tests/ipc/history.json';
import rows from '../../tests/ipc/app-rows.json';
import foundRows from '../../tests/ipc/found-rows.json';
import startupRows from '../../tests/ipc/startup-rows.json';
import ownUpdate from '../../tests/ipc/own-update.json';
import updateRows from '../../tests/ipc/update-rows.json';
import removalRows from '../../tests/ipc/removal-rows.json';
import { App } from './App.jsx';
import en from './locales/en.json';
import { features } from './features/index.js';

afterEach(clearMocks);

test('the side bar has exactly the features of the engine', () => {
  expect(features.map(({ id }) => id).sort()).toEqual(info.features.map(({ id }) => id).sort());
});

test('the engine only gets the settings it knows', async () => {
  /** @type {unknown[]} */
  const calls = [];
  mockIPC((command, input) => {
    if (command === 'app_info') return info;
    if (command === 'settings_set') calls.push(input);
    return { theme: calls.length > 0 ? 'dark' : 'system', isExpert: true, checksForUpdates: false };
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Settings' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Dark' }));
  expect(calls).toEqual([{ settings: { theme: 'dark', isExpert: true, checksForUpdates: false } }]);
  expect(screen.getByRole('radio', { name: 'Dark' })).toBeChecked();
});

test('Expert mode is switched on every screen, and Settings closes with Escape', async () => {
  /** @type {unknown[]} */
  const calls = [];
  mockEngine({
    settings_set: (input) => {
      calls.push(input);
      return input.settings;
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'History' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Expert mode' }));
  expect(calls).toEqual([
    { settings: { theme: 'system', isExpert: true, checksForUpdates: false } },
  ]);
  const opener = screen.getByRole('button', { name: 'Settings' });
  await userEvent.click(opener);
  expect(screen.getByRole('switch', { name: 'Expert mode' })).toBeChecked();
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
  await waitFor(() => expect(opener).toHaveFocus());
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
    if (command === 'settings_get')
      return { theme: 'system', isExpert: false, checksForUpdates: false };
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
  expect(await screen.findByRole('button', { name: /^Example/ })).toHaveTextContent('100 B');
  await userEvent.click(screen.getByRole('button', { name: 'Settings' }));
  await userEvent.click(screen.getByRole('button', { name: 'Done' }));
  await userEvent.click(screen.getByRole('button', { name: 'History' }));
  await userEvent.click(screen.getByRole('button', { name: 'Applications' }));
  expect(screen.getByRole('button', { name: /^Example/ })).toBeVisible();
  expect(scans).toBe(1);
  await userEvent.click(screen.getByRole('button', { name: 'Read again' }));
  expect(await screen.findByRole('button', { name: /^Example/ })).toHaveTextContent('100 B');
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
  await screen.findByRole('button', { name: /^Example/ });
  await userEvent.click(screen.getByRole('button', { name: 'Stop measuring' }));
  expect(await screen.findByRole('button', { name: 'Read again' })).toBeVisible();
  expect(screen.getByRole('button', { name: /^Example/ })).toHaveTextContent('Unknown');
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

test('the review of a removal asks with ids, shows sizes when they come, and stops when left', async () => {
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
  await userEvent.click(await screen.findByRole('button', { name: /^Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall' }));
  expect(await screen.findByText('1 item selected, measuring sizes')).toBeVisible();
  channel.onmessage({
    type: 'partial',
    rows: [{ id: item?.id, size: { kind: 'known', bytes: 2048 } }],
  });
  expect(await screen.findByText('1 item selected, 2 KB')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(await screen.findByRole('button', { name: /^Example/ })).toBeVisible();
  expect(stopped).toContain('measure');
});

test('without a plan the review says why and can be tried again', async () => {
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
  await userEvent.click(await screen.findByRole('button', { name: /^Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall' }));
  expect(await screen.findByRole('alert')).toHaveTextContent(en.problem.PLACES_UNKNOWN);
  isBroken = false;
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByText(en.review.nothing)).toBeVisible();
});

/**
 * Opens the review of the example app, with an engine that does what `execute` says.
 *
 * @param {(input: any) => string} execute Stands in for the removal.
 * @param {Record<string, (input: any) => unknown>} [more] Commands that differ.
 * @returns {Promise<{ scans: () => number }>} How often the list was read.
 */
async function openReview(execute, more = {}) {
  let scans = 0;
  mockEngine({
    job_start: (input) => {
      scans += 1;
      return oneApp(input);
    },
    apps_details: () => Promise.reject({ code: 'APP_NOT_FOUND', detail: '' }),
    plan_create: () => plan,
    plan_measure: () => 'measure',
    plan_execute: execute,
    ...more,
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: /^Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Uninstall' }));
  return { scans: () => scans };
}

test('a removal goes on behind other screens, tells its result and reads the list again', async () => {
  /** @type {any} */
  let channel;
  const { scans } = await openReview(({ planId, itemIds, skipUninstaller, events }) => {
    expect(planId).toBe(plan.id);
    expect(itemIds).toEqual(plan.items.map(({ id }) => id));
    expect(skipUninstaller).toBe(false);
    channel = events;
    return 'removal';
  });
  await userEvent.click(await screen.findByRole('button', { name: 'Uninstall and move' }));
  channel.onmessage({ type: 'partial', rows: removalRows.slice(0, 1) });
  expect(await screen.findByText('The uninstaller of Example is running')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Updates' }));
  channel.onmessage({
    type: 'partial',
    rows: [...removalRows.slice(1), { type: 'next', plan }],
  });
  channel.onmessage({ type: 'done', outcome: 'finished' });
  await userEvent.click(screen.getByRole('button', { name: 'Applications' }));
  const heading = await screen.findByRole('heading', { level: 1 });
  expect(heading).toHaveTextContent('Example was removed. 1 item was left in place');
  expect(screen.getByText(en.why.inUse)).toBeVisible();
  expect(scans()).toBe(2);
  // What was found later needs a review of its own.
  await userEvent.click(screen.getByRole('button', { name: 'Review' }));
  expect(await screen.findByRole('heading', { name: 'Remove Example?' })).toBeVisible();
});

test('an uninstaller that was cancelled can be left out, but only after a new review', async () => {
  /** @type {boolean[]} */
  const skipped = [];
  await openReview(({ skipUninstaller, events }) => {
    skipped.push(skipUninstaller);
    events.onmessage({ type: 'failed', error: { code: 'STILL_INSTALLED', detail: '' } });
    return 'removal';
  });
  await userEvent.click(await screen.findByRole('button', { name: 'Uninstall and move' }));
  expect(await screen.findByRole('alert')).toHaveTextContent(en.problem.STILL_INSTALLED);
  await userEvent.click(screen.getByRole('button', { name: en.working.without }));
  expect(await screen.findByText(en.review.skips)).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Move items' }));
  expect(await screen.findByRole('alert')).toBeVisible();
  expect(skipped).toEqual([false, true]);
});

test('the history puts back, says why something stayed, and asks before it deletes for good', async () => {
  /** @type {unknown[]} */
  const calls = [];
  mockEngine({
    history_list: () => history,
    history_restore: (input) => {
      calls.push(input);
      return [{ id: 'one', left: 'taken' }];
    },
    quarantine_purge: (input) => {
      calls.push(input);
      return [{ id: 'one', left: null }];
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'History' }));
  expect(await screen.findByText(/^1 removal could not be read/)).toBeVisible();
  const input = { entryId: 'removal', itemIds: ['one'] };
  await userEvent.click(screen.getByRole('button', { name: /Example/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Put 1 item back' }));
  expect(await screen.findByText(/^1 item could not be changed/)).toBeVisible();
  expect(screen.getByText(en.why.taken)).toBeVisible();
  expect(calls).toEqual([input]);

  // A double click asks and takes the question back.
  await userEvent.dblClick(screen.getByRole('button', { name: en.history.purge }));
  await userEvent.click(screen.getByRole('button', { name: en.history.purge }));
  expect(calls).toHaveLength(1);
  await userEvent.click(screen.getByRole('button', { name: en.history.purgeConfirm }));
  expect(calls).toEqual([input, input]);
});

/** The rows of a scan with ids that differ, as the engine makes them. */
const leftoverRows = foundRows.map((row, index) =>
  'items' in row
    ? { ...row, items: row.items?.map((item) => ({ ...item, id: `item-${index}` })) }
    : row,
);

test('leftovers are looked for on demand, chosen, reviewed and moved', async () => {
  /** @type {string[]} */
  const scans = [];
  /** @type {any} */
  let removal;
  const chosen = {
    ...plan,
    about: 'leftovers',
    appId: null,
    uninstaller: null,
    appName: 'Harbor Notes',
  };
  mockEngine({
    job_start: ({ feature, events }) => {
      scans.push(feature);
      if (feature === 'leftovers') events.onmessage({ type: 'partial', rows: leftoverRows });
      events.onmessage({ type: 'done', outcome: 'finished' });
      return 'scan';
    },
    plan_choose: (input) => {
      expect(input).toEqual({ feature: 'leftovers', itemIds: ['item-0'] });
      return chosen;
    },
    plan_measure: () => 'measure',
    plan_execute: ({ events }) => {
      removal = events;
      return 'removal';
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Remaining Files' }));
  expect(scans).not.toContain('leftovers');
  await userEvent.click(screen.getByRole('button', { name: en.leftovers.look }));
  const notes = await screen.findByRole('checkbox', { name: 'Everything of Harbor Notes' });
  expect(notes).not.toBeChecked();
  // The owner is unknown, so there is no checkbox before the folders are looked at.
  await userEvent.click(screen.getByRole('button', { name: /^Unknown owner/ }));
  const zebra = screen.getByRole('checkbox', { name: 'C:\\ProgramData\\Zebra' });
  expect(screen.getByText(en.leftovers.uncertain)).toBeVisible();
  expect(screen.getByRole('button', { name: en.found.review })).toBeDisabled();

  // One with an unknown owner is always alone.
  await userEvent.click(notes);
  await userEvent.click(zebra);
  expect(notes).not.toBeChecked();
  await userEvent.click(notes);
  expect(zebra).not.toBeChecked();
  const all = screen.getByRole('switch', { name: en.leftovers.selectAll });
  await userEvent.click(all);
  expect(notes).toBeChecked();
  expect(zebra).not.toBeChecked();
  await userEvent.click(all);
  await userEvent.click(notes);
  await userEvent.click(screen.getByRole('button', { name: 'History' }));
  await userEvent.click(screen.getByRole('button', { name: 'Remaining Files' }));
  await userEvent.click(screen.getByRole('button', { name: en.found.review }));

  expect(
    await screen.findByRole('heading', { name: 'Move the leftovers of Harbor Notes?' }),
  ).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Move items' }));
  removal.onmessage({ type: 'partial', rows: removalRows.slice(1, 2) });
  removal.onmessage({ type: 'done', outcome: 'finished' });
  expect(await screen.findByText('The leftovers of Harbor Notes were moved')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: 'Done' }));
  // The old list is out of date.
  expect(await screen.findByRole('button', { name: en.leftovers.look })).toBeVisible();
});

test('a choice that is too old says so and keeps the list', async () => {
  mockEngine({
    job_start: ({ feature, events }) => {
      if (feature === 'cleanup') events.onmessage({ type: 'partial', rows: leftoverRows });
      events.onmessage({ type: 'done', outcome: 'finished' });
      return 'scan';
    },
    plan_choose: () => Promise.reject({ code: 'PLAN_EXPIRED', detail: '' }),
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Cleanup' }));
  await userEvent.click(screen.getByRole('button', { name: en.cleanup.look }));
  await userEvent.click(await screen.findByRole('button', { name: /^App caches/ }));
  await userEvent.click(screen.getByRole('checkbox', { name: 'Everything of App caches' }));
  expect(screen.getByText(/Tidal Chat is open/)).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: en.found.review }));
  expect(await screen.findByRole('alert')).toHaveTextContent(en.cleanup.problem.PLAN_EXPIRED);
});

/**
 * An engine that sends rows for one feature, and nothing for the others.
 *
 * @param {string} wanted The feature.
 * @param {unknown[]} rows Its rows.
 * @returns {(input: any) => string} The answer to `job_start`.
 */
const sends =
  (wanted, rows) =>
  ({ feature, events }) => {
    if (feature === wanted) events.onmessage({ type: 'partial', rows });
    events.onmessage({ type: 'done', outcome: 'finished' });
    return 'scan';
  };

test('the switch of a startup item shows what the system says', async () => {
  /** @type {any[]} */
  const answers = [
    { state: 'off', left: null },
    { state: 'off', left: 'declined' },
  ];
  /** @type {unknown[]} */
  const calls = [];
  mockEngine({
    job_start: sends('startup', startupRows),
    startup_set: (input) => {
      calls.push(input);
      return answers.shift() ?? Promise.reject({ code: 'BUSY', detail: '' });
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Startup Programs' }));
  let chat = await screen.findByRole('switch', { name: 'Start Tidal Chat by itself' });
  expect(chat).toBeChecked();
  // Windows lets no other program switch apps from the Store.
  expect(screen.getAllByRole('switch', { name: /by itself$/ })).toHaveLength(1);
  expect(screen.getByText(en.startup.managed)).toBeVisible();
  expect(screen.getByText(/C:\\ProgramData\\Startup/)).toBeVisible();

  await userEvent.click(screen.getByRole('button', { name: 'Disabled' }));
  expect(screen.queryByRole('switch', { name: /Tidal Chat/ })).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'All programs' }));
  chat = screen.getByRole('switch', { name: 'Start Tidal Chat by itself' });
  await userEvent.click(chat);
  await waitFor(() => expect(chat).not.toBeChecked());
  const itemId = '00000000-0000-0000-0000-000000000001';
  expect(calls).toEqual([{ itemId, isOn: false }]);
  await userEvent.click(chat);
  expect(await screen.findByText(/Tidal Chat was not switched/)).toHaveTextContent(en.why.declined);
  expect(chat).not.toBeChecked();
  await userEvent.click(chat);
  expect(await screen.findByText(new RegExp(en.problem.BUSY))).toBeVisible();
});

test('extensions of browsers are shown without a choice', async () => {
  // This one also stands in for the clipboard.
  const user = userEvent.setup();
  mockEngine({ job_start: sends('extensions', leftoverRows) });
  render(<App />);
  await user.click(await screen.findByRole('button', { name: 'Extensions' }));
  await user.click(screen.getByRole('button', { name: en.extensions.look }));
  await user.click(await screen.findByRole('button', { name: /^Installers in Downloads/ }));
  expect(
    screen.getByRole('checkbox', { name: 'Everything of Installers in Downloads' }),
  ).not.toBeChecked();
  await user.click(screen.getByRole('button', { name: /^Browser extensions/ }));
  expect(screen.queryByRole('checkbox')).toBeNull();
  expect(screen.getByText(/:\/\/extensions|about:addons/)).toBeVisible();
  const address = screen.getByRole('button', { name: en.extensions.browser.copy });
  await user.click(address);
  expect(screen.getByText(en.extensions.browser.copied)).toBeVisible();
});

test('newer versions are looked for on demand, and only a known page can be opened', async () => {
  /** @type {string[]} */
  const scans = [];
  /** @type {unknown[]} */
  const opened = [];
  mockEngine({
    job_start: (input) => {
      scans.push(input.feature);
      return sends('updates', updateRows)(input);
    },
    update_open: (input) => {
      opened.push(input);
      return opened.length > 1 ? Promise.reject({ code: 'OPEN_FAILED', detail: '' }) : null;
    },
    own_update: () => {
      throw new Error('This was not allowed');
    },
  });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Updates' }));
  expect(scans).not.toContain('updates');
  expect(screen.getByText(/WinGet, a part of Windows/)).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: en.updates.look }));
  expect(await screen.findByText('4.1 to 4.2')).toBeVisible();
  expect(screen.getByText('1 of 2 checked apps out of date')).toBeVisible();
  // What nobody knows is not called up to date.
  await userEvent.click(screen.getByRole('switch', { name: en.updates.showCurrent }));
  expect(screen.getByText('2.0 · Up to date')).toBeVisible();
  expect(screen.queryByText('Tidal Chat')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: /Not checked/ }));
  expect(screen.getByText('Tidal Chat')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: /^Harbor Notes/ }));
  expect(screen.getByText(en.updates.noAnswer.homebrew)).toBeVisible();
  const open = screen.getByRole('button', { name: 'Open page of Harbor Notes' });
  await userEvent.click(open);
  expect(opened).toEqual([{ appId: 'example' }]);
  expect(screen.queryByRole('alert')).toBeNull();
  await userEvent.click(open);
  expect(await screen.findByRole('alert')).toHaveTextContent('did not open');
});

test('a stopped check says nothing about any app', async () => {
  mockEngine({ job_start: sends('updates', updateRows.slice(0, 1)) });
  render(<App />);
  await userEvent.click(await screen.findByRole('button', { name: 'Updates' }));
  await userEvent.click(screen.getByRole('button', { name: en.updates.look }));
  expect(await screen.findByRole('button', { name: en.updates.look })).toBeVisible();
  expect(screen.queryByText('Harbor Notes')).toBeNull();
});

test('a new version of PhUninstaller is installed on demand, and a problem changes nothing', async () => {
  /** @type {((message: object) => void)[]} */
  const jobs = [];
  /** @type {unknown[]} */
  const stopped = [];
  mockEngine({
    settings_get: () => ({ theme: 'system', isExpert: false, checksForUpdates: true }),
    own_update: () => ownUpdate,
    own_update_install: ({ events }) => {
      jobs.push((message) => events.onmessage(message));
      return `job-${jobs.length}`;
    },
    job_cancel: ({ jobId }) => {
      stopped.push(jobId);
      return null;
    },
  });
  render(<App />);
  const install = { name: en.settings.updates.install };
  await userEvent.click(await screen.findByRole('button', install));
  act(() => jobs[0]?.({ type: 'progress', checked: 40 }));
  expect(screen.getByText('Downloading, 40 %')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: en.settings.updates.stop }));
  expect(stopped).toEqual(['job-1']);
  act(() => jobs[0]?.({ type: 'done', outcome: 'cancelled' }));

  await userEvent.click(screen.getByRole('button', install));
  act(() => jobs[1]?.({ type: 'failed', error: { code: 'UPDATE_FAILED', detail: '' } }));
  expect(screen.getByRole('alert')).toHaveTextContent(en.problem.UPDATE_FAILED);

  await userEvent.click(screen.getByRole('button', install));
  act(() => jobs[2]?.({ type: 'progress', checked: 100 }));
  act(() => jobs[2]?.({ type: 'done', outcome: 'finished' }));
  expect(screen.getByText(en.settings.updates.installing)).toBeVisible();
  // Installing cannot be stopped half way.
  expect(screen.queryByRole('button', { name: en.settings.updates.stop })).toBeNull();
  expect(screen.queryByRole('button', install)).toBeNull();
});

test('a new version of PhUninstaller is only looked for at the start if that is allowed', async () => {
  let asked = 0;
  mockEngine({
    settings_get: () => ({ theme: 'system', isExpert: false, checksForUpdates: true }),
    own_update: () => {
      asked += 1;
      return asked === 1 ? ownUpdate : Promise.reject({ code: 'UPDATE_CHECK_FAILED', detail: '' });
    },
  });
  render(<App />);
  expect(await screen.findByText('Version 2.0.0 is out.')).toBeVisible();
  await userEvent.click(screen.getByRole('button', { name: en.settings.updates.later }));
  expect(screen.queryByText('Version 2.0.0 is out.')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByRole('switch', { name: en.settings.updates.label })).toBeChecked();
  await userEvent.click(screen.getByRole('button', { name: en.settings.updates.now }));
  expect(await screen.findByText(en.problem.UPDATE_CHECK_FAILED)).toBeVisible();
  expect(screen.queryByText(en.settings.updates.current)).toBeNull();
  expect(asked).toBe(2);
});
