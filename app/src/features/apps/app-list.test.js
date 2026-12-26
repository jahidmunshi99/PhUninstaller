/** @file Tests for the list while it is read. */
import { expect, test } from 'vitest';
import rows from '../../../../tests/ipc/app-rows.json';
import { addEvents, EMPTY_LIST } from './app-list.js';

const [app, update, ...places] = rows;

test('names come first and sizes later', () => {
  const named = addEvents(EMPTY_LIST, [{ type: 'partial', rows: [app, ...places] }]);
  expect(named).toMatchObject({
    phase: 'reading',
    hidden: 3,
    unreadable: 1,
    failedPlaces: ['registryAllUsers'],
    apps: [{ name: 'Example', size: null }],
  });
  const measured = addEvents(named, [
    { type: 'partial', rows: [update] },
    { type: 'progress', checked: 1 },
  ]);
  expect(measured).toMatchObject({ phase: 'measuring', measured: 1 });
  expect(measured.apps).toEqual([{ ...named.apps[0], size: { kind: 'known', bytes: 100 } }]);
});

test('after a stop the apps stay and their sizes are unknown', () => {
  const list = addEvents(EMPTY_LIST, [
    { type: 'partial', rows: [app] },
    { type: 'done', outcome: 'cancelled' },
  ]);
  expect(list).toMatchObject({ phase: 'stopped', apps: [{ size: { kind: 'unknown' } }] });
});

test('a row in the wrong form ends in an error and stays one', () => {
  const list = addEvents(EMPTY_LIST, [{ type: 'partial', rows: [{ type: 'app' }] }]);
  expect(list).toMatchObject({ phase: 'failed', problem: 'INTERNAL' });
  expect(addEvents(list, [{ type: 'done', outcome: 'finished' }])).toBe(list);
});
