/** @file Looks for newer versions, but only when the user asks for it. */
import { useCallback, useEffect, useRef, useState } from 'react';
import * as v from 'valibot';
import { scan } from '../../lib/job.js';
import { updateRowSchema } from '../../lib/schemas.js';

/** @typedef {import('../../lib/schemas.js').JobEvent} JobEvent */

/**
 * @typedef {object} UpdateList
 * @property {'idle' | 'looking' | 'ready' | 'failed'} phase How far it is.
 * @property {import('../../lib/schemas.js').AppUpdate[]} updates Apps with a newer version.
 * @property {import('../../lib/schemas.js').UpdateSummary | null} summary What else there is to say.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it failed.
 */

/** @type {UpdateList} */
export const NOT_ASKED = { phase: 'idle', updates: [], summary: null, problem: null };

/**
 * Adds messages to the list.
 *
 * @param {UpdateList} list The list so far.
 * @param {JobEvent[]} events The messages.
 * @returns {UpdateList} The new list.
 */
export function addUpdates(list, events) {
  return events.reduce((before, event) => {
    if (event.type === 'failed') return { ...before, phase: 'failed', problem: event.error.code };
    if (event.type === 'done') {
      if (before.phase === 'failed') return before;
      // After a stop there is no summary, and half an answer would look like a whole one.
      return before.summary ? { ...before, phase: 'ready' } : NOT_ASKED;
    }
    if (event.type !== 'partial') return before;
    const rows = v.safeParse(v.array(updateRowSchema), event.rows);
    if (!rows.success) return { ...before, phase: 'failed', problem: 'INTERNAL' };
    return rows.output.reduce(
      (all, row) =>
        row.type === 'summary'
          ? { ...all, summary: row }
          : { ...all, updates: [...all.updates, row] },
      before,
    );
  }, list);
}

/**
 * Keeps the list until it is asked for again.
 *
 * @returns {{ list: UpdateList, look: () => void, stop: () => void, forget: () => void }} The list,
 *   and ways to start, to stop and to forget it.
 */
export function useUpdates() {
  const [list, setList] = useState(NOT_ASKED);
  const running = useRef(/** @type {import('../../lib/job.js').Scan | null} */ (null));
  const look = useCallback(() => {
    running.current?.leave();
    setList({ ...NOT_ASKED, phase: 'looking' });
    running.current = scan('updates', (events) => setList((before) => addUpdates(before, events)));
  }, []);
  const stop = useCallback(() => running.current?.stop(), []);
  const forget = useCallback(() => {
    running.current?.leave();
    setList(NOT_ASKED);
  }, []);
  useEffect(() => () => running.current?.leave(), []);
  return { list, look, stop, forget };
}
