/** @file Reads what starts by itself, and switches it. */
import { useCallback, useEffect, useRef, useState } from 'react';
import * as v from 'valibot';
import { setStartup } from '../../lib/ipc.js';
import { scan } from '../../lib/job.js';
import { startupRowSchema } from '../../lib/schemas.js';

/** @typedef {import('../../lib/schemas.js').StartupItem} StartupItem */
/** @typedef {import('../../lib/schemas.js').JobEvent} JobEvent */

/**
 * @typedef {object} StartupList
 * @property {'reading' | 'ready' | 'failed'} phase How far it is.
 * @property {StartupItem[]} items The items.
 * @property {string[]} unreadable Places that could not be read.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it failed.
 */

/**
 * Something that was not switched, and why: a reason of the system, or an error of the engine.
 *
 * @typedef {{ name: string, why: string }} NotSwitched
 */

/** @type {StartupList} */
export const NOT_READ = { phase: 'reading', items: [], unreadable: [], problem: null };

/**
 * Adds messages to the list.
 *
 * @param {StartupList} list The list so far.
 * @param {JobEvent[]} events The messages.
 * @returns {StartupList} The new list.
 */
export function addStartup(list, events) {
  return events.reduce((before, event) => {
    if (event.type === 'failed') return { ...before, phase: 'failed', problem: event.error.code };
    if (event.type === 'done')
      return before.phase === 'failed' ? before : { ...before, phase: 'ready' };
    if (event.type !== 'partial') return before;
    const rows = v.safeParse(v.array(startupRowSchema), event.rows);
    if (!rows.success) return { ...before, phase: 'failed', problem: 'INTERNAL' };
    return rows.output.reduce(
      (all, row) =>
        row.type === 'summary'
          ? { ...all, unreadable: row.unreadable }
          : { ...all, items: [...all.items, row] },
      before,
    );
  }, list);
}

/**
 * Reads the list as soon as the screen is open.
 *
 * @returns {{ list: StartupList, busyId: string | null, notSwitched: NotSwitched | null, read: () => void, onSwitch: (item: StartupItem, isOn: boolean) => void }}
 *   The list, the item that is being switched, the last one that was not, and ways to read again and
 *   to switch.
 */
export function useStartup() {
  const [list, setList] = useState(NOT_READ);
  const [busyId, setBusyId] = useState(/** @type {string | null} */ (null));
  const [notSwitched, setNotSwitched] = useState(/** @type {NotSwitched | null} */ (null));
  const isSwitching = useRef(false);
  const running = useRef(/** @type {import('../../lib/job.js').Scan | null} */ (null));

  const start = useCallback(() => {
    running.current?.leave();
    running.current = scan('startup', (events) => setList((before) => addStartup(before, events)));
  }, []);
  const read = useCallback(() => {
    setList(NOT_READ);
    setNotSwitched(null);
    start();
  }, [start]);
  useEffect(() => {
    start();
    return () => running.current?.leave();
  }, [start]);

  const onSwitch = useCallback(
    /** @type {(item: StartupItem, isOn: boolean) => void} */
    ({ id, name }, isOn) => {
      // The switches stay usable, because a disabled one would lose the focus.
      if (isSwitching.current) return;
      isSwitching.current = true;
      setBusyId(id);
      setNotSwitched(null);
      setStartup(id, isOn).then(
        ({ state, left }) => {
          isSwitching.current = false;
          setBusyId(null);
          // What the system says counts, and not what was wanted.
          setList((before) => ({
            ...before,
            items: before.items.map((item) => (item.id === id ? { ...item, state } : item)),
          }));
          if (left) setNotSwitched({ name, why: `why.${left}` });
        },
        ({ code }) => {
          isSwitching.current = false;
          setBusyId(null);
          setNotSwitched({ name, why: `problem.${code}` });
        },
      );
    },
    [],
  );
  return { list, busyId, notSwitched, read, onSwitch };
}
