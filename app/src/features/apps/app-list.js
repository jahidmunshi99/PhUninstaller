/** @file The app list while it is read. The engine sends names first, then icons, then sizes. */
import * as v from 'valibot';
import { appRowSchema } from '../../lib/schemas.js';

/**
 * An app as the list shows it.
 *
 * @typedef {object} AppItem
 * @property {string} id Its id from the engine.
 * @property {string} name Its name.
 * @property {string | null} publisher Who made it, if known.
 * @property {string | null} version Its version, if the system recorded one.
 * @property {import('../../lib/format.js').Size | null} size Its size, or null while it is not measured.
 * @property {string | null} installed The day it was installed, as ISO date, if known.
 * @property {'currentUser' | 'allUsers'} scope For whom it is installed.
 * @property {string | undefined} [icon] Its icon, as a `data:` address.
 */

/**
 * The list and how far it is.
 *
 * @typedef {object} AppList
 * @property {'reading' | 'measuring' | 'ready' | 'stopped' | 'failed'} phase What is going on.
 * @property {AppItem[]} apps The apps so far.
 * @property {number} measured How many apps have been measured.
 * @property {number} hidden How many system entries are not shown.
 * @property {number} unreadable How many entries could not be read.
 * @property {import('../../lib/schemas.js').AppPlace[]} failedPlaces Places that could not be read.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why nothing could be read.
 */

/** @type {AppList} */
export const EMPTY_LIST = {
  phase: 'reading',
  apps: [],
  measured: 0,
  hidden: 0,
  unreadable: 0,
  failedPlaces: [],
  problem: null,
};

/**
 * Takes in what the engine sent.
 *
 * @param {AppList} list The list so far.
 * @param {import('../../lib/schemas.js').JobEvent[]} events What came since then, oldest first.
 * @returns {AppList} The new list.
 */
export function addEvents(list, events) {
  if (list.phase === 'failed') return list;
  const next = { ...list };
  const apps = new Map(list.apps.map((app) => [app.id, app]));
  for (const event of events) {
    if (event.type === 'progress') next.measured = event.checked;
    if (event.type === 'partial') {
      const rows = v.safeParse(v.array(appRowSchema), event.rows);
      if (!rows.success) return { ...next, phase: 'failed', problem: 'INTERNAL' };
      for (const row of rows.output) addRow(next, apps, row);
    }
    if (event.type === 'done') next.phase = event.outcome === 'finished' ? 'ready' : 'stopped';
    if (event.type === 'failed') {
      next.phase = 'failed';
      next.problem = event.error.code;
    }
  }
  const isOver = next.phase !== 'reading' && next.phase !== 'measuring';
  next.apps = [...apps.values()].map((app) =>
    isOver && !app.size ? { ...app, size: { kind: 'unknown' } } : app,
  );
  return next;
}

/**
 * Takes in one row.
 *
 * @param {AppList} list Changed in place.
 * @param {Map<string, AppItem>} apps Changed in place.
 * @param {import('../../lib/schemas.js').AppRow} row The row.
 */
function addRow(list, apps, row) {
  if (row.type === 'app') {
    const { id, name, publisher, version, installed, scope } = row;
    apps.set(id, { id, name, publisher, version, installed, scope, size: null });
  } else if (row.type === 'update') {
    const app = apps.get(row.id);
    if (app) {
      apps.set(row.id, {
        ...app,
        size: row.size ?? app.size,
        icon: row.icon ?? app.icon,
        publisher: row.publisher ?? app.publisher,
        installed: row.installed ?? app.installed,
      });
    }
    list.phase = 'measuring';
  } else if (row.type === 'place') {
    list.hidden += row.hidden;
    list.unreadable += row.unreadable;
  } else {
    list.failedPlaces = [...list.failedPlaces, row.place];
  }
}
