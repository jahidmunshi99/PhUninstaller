/** @file Reads the installed apps and keeps them while other screens are open. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { cancelJob, EngineProblem, startJob } from '../../lib/ipc.js';
import { addEvents, EMPTY_LIST } from './app-list.js';

/** Hundreds of small messages arrive within seconds. They are shown together, this often. */
const SHOW_EVERY_MS = 100;

/** @typedef {import('../../lib/schemas.js').JobEvent} JobEvent */

/**
 * Reads the list once at the start and again on demand.
 *
 * @param {boolean} isReady If the engine can be asked already.
 * @returns {{ list: import('./app-list.js').AppList, refresh: () => void, stop: () => void }}
 *   The list, a way to read it again, and a way to stop measuring.
 */
export function useAppList(isReady) {
  const [list, setList] = useState(EMPTY_LIST);
  const scan = useRef(/** @type {ReturnType<typeof read> | null} */ (null));

  const start = useCallback(() => {
    scan.current?.leave();
    scan.current = read((events) => setList((before) => addEvents(before, events)));
  }, []);
  const refresh = useCallback(() => {
    setList(EMPTY_LIST);
    start();
  }, [start]);
  const stop = useCallback(() => scan.current?.stop(), []);

  useEffect(() => {
    if (!isReady) return undefined;
    start();
    return () => scan.current?.leave();
  }, [isReady, start]);

  return { list, refresh, stop };
}

/**
 * Starts one scan.
 *
 * @param {(events: JobEvent[]) => void} show Gets the messages in bundles.
 * @returns {{ stop: () => void, leave: () => void }} `stop` ends the scan and still shows what it
 *   says last. `leave` ends it and shows nothing more.
 */
function read(show) {
  /** @type {JobEvent[]} */
  let waiting = [];
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  let isLeft = false;

  /** @param {JobEvent} event A message. */
  const receive = (event) => {
    if (isLeft) return;
    waiting.push(event);
    timer ??= setTimeout(() => {
      timer = undefined;
      const events = waiting;
      waiting = [];
      show(events);
    }, SHOW_EVERY_MS);
  };
  const job = startJob('apps', receive);
  job.catch((problem) => {
    const code = problem instanceof EngineProblem ? problem.code : 'INTERNAL';
    receive({ type: 'failed', error: { code, detail: '' } });
  });
  // If it cannot be stopped, it has ended already.
  const stop = () => void job.then(cancelJob).catch(() => {});
  return {
    stop,
    leave: () => {
      isLeft = true;
      clearTimeout(timer);
      stop();
    },
  };
}
