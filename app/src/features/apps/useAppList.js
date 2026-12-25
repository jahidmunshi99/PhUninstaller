/** @file Reads the installed apps and keeps them while other screens are open. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { scan } from '../../lib/job.js';
import { addEvents, EMPTY_LIST } from './app-list.js';

/**
 * Reads the list once at the start and again on demand.
 *
 * @param {boolean} isReady If the engine can be asked already.
 * @returns {{ list: import('./app-list.js').AppList, refresh: () => void, stop: () => void }}
 *   The list, a way to read it again, and a way to stop measuring.
 */
export function useAppList(isReady) {
  const [list, setList] = useState(EMPTY_LIST);
  const running = useRef(/** @type {import('../../lib/job.js').Scan | null} */ (null));

  const start = useCallback(() => {
    running.current?.leave();
    running.current = scan('apps', (events) => setList((before) => addEvents(before, events)));
  }, []);
  const refresh = useCallback(() => {
    setList(EMPTY_LIST);
    start();
  }, [start]);
  const stop = useCallback(() => running.current?.stop(), []);

  useEffect(() => {
    if (!isReady) return undefined;
    start();
    return () => running.current?.leave();
  }, [isReady, start]);

  return { list, refresh, stop };
}
