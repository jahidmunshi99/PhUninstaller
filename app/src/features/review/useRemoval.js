/** @file Lets the engine carry out a plan, and collects what it tells. */
import * as v from 'valibot';
import { useCallback, useRef, useState } from 'react';
import { cancelJob, EngineProblem, executePlan } from '../../lib/ipc.js';
import { removalRowSchema } from '../../lib/schemas.js';

/** @typedef {import('../../lib/schemas.js').ItemResult} ItemResult */

/**
 * How far a removal is.
 *
 * @typedef {object} RemovalState
 * @property {'idle' | 'working' | 'done' | 'failed'} phase Where it is.
 * @property {'uninstaller' | 'items' | 'admin' | null} step What it is doing.
 * @property {ItemResult[]} items What happened so far.
 * @property {import('../../lib/schemas.js').Plan | null} next What is left for a new review.
 * @property {import('../../lib/schemas.js').ErrorCode | 'STOPPED' | null} problem Why it failed.
 */

/** @type {RemovalState} */
const IDLE = { phase: 'idle', step: null, items: [], next: null, problem: null };

/**
 * One removal after the other.
 *
 * @param {(isWorking: boolean) => void} onWorking Told when one starts and when it ends.
 * @returns {{ state: RemovalState, start: (planId: string, itemIds: string[], skipUninstaller: boolean) => void, stop: () => void, reset: () => void }}
 *   How far it is, a way to start, to stop, and to forget the result.
 */
export function useRemoval(onWorking) {
  const [state, setState] = useState(IDLE);
  const job = useRef(/** @type {Promise<string> | null} */ (null));

  const start = useCallback(
    /** @type {(planId: string, itemIds: string[], skipUninstaller: boolean) => void} */
    (planId, itemIds, skipUninstaller) => {
      setState({ ...IDLE, phase: 'working' });
      onWorking(true);
      /** @param {import('../../lib/schemas.js').JobEvent} event A message. */
      const receive = (event) => {
        setState((before) => add(before, event));
        if (event.type === 'done' || event.type === 'failed') onWorking(false);
      };
      job.current = executePlan(planId, itemIds, skipUninstaller, receive);
      job.current.catch((problem) => {
        const code = problem instanceof EngineProblem ? problem.code : 'INTERNAL';
        receive({ type: 'failed', error: { code, detail: '' } });
      });
    },
    [onWorking],
  );
  // If it cannot be stopped, it has ended already.
  const stop = useCallback(() => void job.current?.then(cancelJob).catch(() => {}), []);
  const reset = useCallback(() => setState(IDLE), []);
  return { state, start, stop, reset };
}

/**
 * Adds a message to what is known.
 *
 * @param {RemovalState} state What is known.
 * @param {import('../../lib/schemas.js').JobEvent} event The message.
 * @returns {RemovalState} The new state.
 */
export function add(state, event) {
  if (event.type === 'failed') return { ...state, phase: 'failed', problem: event.error.code };
  if (event.type === 'done') {
    const isStopped = event.outcome === 'cancelled' && state.items.length === 0;
    return isStopped
      ? { ...state, phase: 'failed', problem: 'STOPPED' }
      : { ...state, phase: 'done' };
  }
  if (event.type !== 'partial') return state;
  const rows = v.safeParse(v.array(removalRowSchema), event.rows);
  // The history has everything, also if a message cannot be read.
  if (!rows.success) return state;
  return rows.output.reduce((before, row) => {
    if (row.type === 'step') return { ...before, step: row.step };
    if (row.type === 'next') return { ...before, next: row.plan };
    return { ...before, items: [...before.items, row] };
  }, state);
}
