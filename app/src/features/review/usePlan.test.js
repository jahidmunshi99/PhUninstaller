/** @file Tests for the sizes of a plan. */
import { expect, test } from 'vitest';
import example from '../../../../tests/ipc/plan.json';
import { addSizes } from './usePlan.js';

const [item] = /** @type {any[]} */ (example.items);
const plan = /** @type {import('./ReviewScreen.jsx').PlanView} */ ({
  ...example,
  items: ['a', 'b'].map((id) => ({ ...item, id, size: null })),
});
const size = { kind: 'known', bytes: 5 };

test('only an item with a new size becomes a new object', () => {
  const next = addSizes(plan, [{ type: 'partial', rows: [{ id: 'a', size }] }]);
  expect(next.items.map((it) => it.size)).toEqual([size, null]);
  expect(next.items[1]).toBe(plan.items[1]);
});

test('at the end a size that did not come is unknown', () => {
  const next = addSizes(plan, [
    { type: 'partial', rows: [{ id: 'a', size }] },
    { type: 'done', outcome: 'finished' },
  ]);
  expect(next.items.map((it) => it.size)).toEqual([size, { kind: 'unknown' }]);
});
