/** @file What a scan for leftovers or cleanup found, built from the messages of the engine. */
import * as v from 'valibot';
import { foundRowSchema } from '../../lib/schemas.js';

/** @typedef {import('../../lib/schemas.js').FoundGroup} FoundGroup */
/** @typedef {import('../../lib/format.js').Size} Size */

/**
 * @typedef {object} FoundList
 * @property {'idle' | 'looking' | 'measuring' | 'ready' | 'stopped' | 'failed'} phase How far it is.
 * @property {FoundGroup[]} groups The groups with their items.
 * @property {import('../../lib/schemas.js').BrowserProfile[]} browsers The browsers and their
 *   extensions, which are only shown.
 * @property {Record<string, Size>} sizes The sizes that are known, by the ids of the items.
 * @property {number} checked How many places were looked at.
 * @property {{ openApps: string[], isCertain: boolean, unreadable: string[] } | null} summary What
 *   else there is to say.
 * @property {Size | null} bin The size of the bin.
 * @property {string | null} time When it ended, as ISO date and time.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it failed.
 */

/** @type {FoundList} */
export const NOT_LOOKED = {
  phase: 'idle',
  groups: [],
  browsers: [],
  sizes: {},
  checked: 0,
  summary: null,
  bin: null,
  time: null,
  problem: null,
};

/**
 * Adds messages to the list.
 *
 * @param {FoundList} list The list so far.
 * @param {import('../../lib/schemas.js').JobEvent[]} events The messages.
 * @returns {FoundList} The new list.
 */
export function addFound(list, events) {
  /** @type {import('../../lib/schemas.js').JobEvent[]} */
  const joined = [];
  /** @type {unknown[] | null} */
  let rows = null;
  for (const event of events) {
    if (event.type === 'partial' && rows) {
      rows.push(...event.rows);
    } else if (event.type === 'partial') {
      rows = [...event.rows];
      joined.push({ ...event, rows });
    } else {
      rows = null;
      joined.push(event);
    }
  }
  return joined.reduce(add, list);
}

/**
 * Adds one message.
 *
 * @param {FoundList} list The list so far.
 * @param {import('../../lib/schemas.js').JobEvent} event The message.
 * @returns {FoundList} The new list.
 */
function add(list, event) {
  if (event.type === 'progress') return { ...list, checked: event.checked };
  if (event.type === 'failed') return { ...list, phase: 'failed', problem: event.error.code };
  if (event.type === 'done') {
    // Without the summary it was stopped before it knew anything, so the list must not look empty.
    if (!list.summary) return NOT_LOOKED;
    const phase = event.outcome === 'cancelled' ? 'stopped' : 'ready';
    return { ...list, phase, time: new Date().toISOString() };
  }
  const rows = v.safeParse(v.array(foundRowSchema), event.rows);
  if (!rows.success) return { ...list, phase: 'failed', problem: 'INTERNAL' };
  // One copy for all rows: a copy for each of thousands of sizes would take seconds.
  const sizes = { ...list.sizes };
  /** @type {FoundList} */
  const start = { ...list, sizes };
  return rows.output.reduce((before, row) => {
    if (row.type === 'group') {
      return { ...before, groups: [...before.groups, { kind: row.kind, items: row.items }] };
    }
    if (row.type === 'browser') {
      const { browser, profile, extensions } = row;
      return { ...before, browsers: [...before.browsers, { browser, profile, extensions }] };
    }
    if (row.type === 'size') {
      sizes[row.id] = row.size;
      return before;
    }
    if (row.type === 'bin') return { ...before, bin: row.size };
    const { openApps, isCertain, unreadable } = row;
    return { ...before, phase: 'measuring', summary: { openApps, isCertain, unreadable } };
  }, start);
}

/**
 * The size of an item, or null while it is not known yet.
 *
 * @param {FoundList} list The list.
 * @param {FoundGroup['items'][number]} item The item.
 * @returns {Size | null} The size.
 */
export function sizeIn(list, item) {
  // A key takes no space worth counting, and the list does not show a size for it.
  if (item.kind === 'registry') return { kind: 'known', bytes: 0 };
  return list.sizes[item.id] ?? (list.phase === 'measuring' ? null : { kind: 'unknown' });
}

/**
 * Chooses items or takes the choice back. An item with an unknown owner is always alone.
 *
 * @param {FoundGroup[]} groups All groups.
 * @param {ReadonlySet<string>} ticked What is chosen so far.
 * @param {string[]} ids The items that change.
 * @param {boolean} isTicked If they are chosen now.
 * @returns {Set<string>} The new choice.
 */
export function tick(groups, ticked, ids, isTicked) {
  const unknown = new Set(
    groups.flatMap(({ kind, items }) => (kind.code === 'unknown' ? items.map((it) => it.id) : [])),
  );
  if (isTicked && ids.some((id) => unknown.has(id))) return new Set(ids.slice(0, 1));
  const next = new Set(ticked);
  for (const id of ids) {
    if (isTicked) next.add(id);
    else next.delete(id);
  }
  if (isTicked) for (const id of unknown) next.delete(id);
  return next;
}
