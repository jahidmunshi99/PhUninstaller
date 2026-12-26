/** @file Scans for leftovers or cleanup and keeps the result while other screens are open. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { scan } from '../../lib/job.js';
import { addFound, NOT_LOOKED, tick } from './found-list.js';

/**
 * Everything about one scan.
 *
 * @typedef {object} FoundState
 * @property {import('./found-list.js').FoundList} list What was found.
 * @property {ReadonlySet<string>} ticked The items that the user chose.
 * @property {() => void} look Starts a new scan.
 * @property {() => void} stop Stops it.
 * @property {() => void} forget Forgets the result, because it is out of date.
 * @property {(ids: string[], isTicked: boolean) => void} onTick Remembers a choice.
 */

/**
 * Nothing is scanned before the user asks for it.
 *
 * @param {'leftovers' | 'cleanup' | 'extensions'} feature What to look for.
 * @returns {FoundState} The state.
 */
export function useFound(feature) {
  const [list, setList] = useState(NOT_LOOKED);
  const [ticked, setTicked] = useState(/** @type {ReadonlySet<string>} */ (new Set()));
  const running = useRef(/** @type {import('../../lib/job.js').Scan | null} */ (null));

  const forget = useCallback(() => {
    running.current?.leave();
    setList(NOT_LOOKED);
    setTicked(new Set());
  }, []);
  const look = useCallback(() => {
    forget();
    setList({ ...NOT_LOOKED, phase: 'looking' });
    running.current = scan(feature, (events) => setList((before) => addFound(before, events)));
  }, [feature, forget]);
  const stop = useCallback(() => running.current?.stop(), []);
  useEffect(() => () => running.current?.leave(), []);

  const { groups } = list;
  const onTick = useCallback(
    /** @type {(ids: string[], isTicked: boolean) => void} */
    (ids, isTicked) => setTicked((before) => tick(groups, before, ids, isTicked)),
    [groups],
  );
  return { list, ticked, look, stop, forget, onTick };
}
