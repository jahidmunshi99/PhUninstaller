/** @file Tests for the list of leftovers and things to clear. */
import { expect, test } from 'vitest';
import rows from '../../../../tests/ipc/found-rows.json';
import { addFound, NOT_LOOKED, sizeIn, tick } from './found-list.js';

const looking = { ...NOT_LOOKED, phase: /** @type {const} */ ('looking') };

test('the rows of the engine become groups, sizes and what else there is to say', () => {
  const list = addFound(looking, [{ type: 'partial', rows }]);
  expect(list.phase).toBe('measuring');
  expect(list.groups).toHaveLength(7);
  expect(list.browsers).toHaveLength(1);
  expect(list.summary?.openApps).toEqual(['Tidal Chat']);
  expect(list.bin).toEqual({ kind: 'known', bytes: 2048 });
  const done = addFound(list, [{ type: 'done', outcome: 'cancelled' }]);
  expect(done.phase).toBe('stopped');
});

test('a size that did not come is unknown and not zero', () => {
  const [group] = addFound(looking, [{ type: 'partial', rows }]).groups;
  const item = /** @type {NonNullable<typeof group>} */ (group).items[0];
  if (!item) throw new Error('the example has an item');
  expect(sizeIn({ ...looking, phase: 'measuring' }, item)).toBeNull();
  expect(sizeIn({ ...looking, phase: 'ready' }, item)).toEqual({ kind: 'unknown' });
});

test('a scan that was stopped before it knew anything is not an empty result', () => {
  expect(addFound(looking, [{ type: 'done', outcome: 'cancelled' }])).toEqual(NOT_LOOKED);
});

test('a row in the wrong form is a problem', () => {
  const list = addFound(looking, [{ type: 'partial', rows: [{ type: 'other' }] }]);
  expect(list).toMatchObject({ phase: 'failed', problem: 'INTERNAL' });
});

test('an item with an unknown owner is always alone', () => {
  const { groups } = addFound(looking, [
    {
      type: 'partial',
      rows: rows.map((row, index) =>
        'items' in row
          ? { ...row, items: row.items?.map((it) => ({ ...it, id: `${index}` })) }
          : row,
      ),
    },
  ]);
  const first = tick(groups, new Set(), ['0', '2'], true);
  expect([...first]).toEqual(['0', '2']);
  const unknown = tick(groups, first, ['4'], true);
  expect([...unknown]).toEqual(['4']);
  expect([...tick(groups, unknown, ['0'], true)]).toEqual(['0']);
  expect([...tick(groups, unknown, ['4'], false)]).toEqual([]);
});
