/** @file Draws a long list bit by bit. */
import { useEffect, useRef, useState } from 'react';

/** So many rows fill the largest screens a few times. */
const STEP = 100;

/**
 * Draws the first items, and more as soon as the end comes near. Thousands of rows at once would
 * stop the window for seconds. Counts, sums and "choose all" must use the whole list.
 *
 * @template T
 * @param {{ items: readonly T[], children: (item: T, index: number) => import('react').ReactNode, as?: 'li' | 'div' }} props
 *   All items, how to draw one, and what the mark at the end is, so that it fits into its parent.
 * @returns {import('react').ReactElement} The rows, without an element around them.
 */
export function GrowingList({ items, children, as: Mark = 'li' }) {
  const [count, setCount] = useState(STEP);
  const mark = useRef(/** @type {any} */ (null));
  const hasMore = count < items.length;

  useEffect(() => {
    if (!hasMore) return undefined;
    // Looking starts new after every step, because the mark can still be near then.
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) setCount(count + STEP);
      },
      // Also counts for the part of the window that scrolls.
      /** @type {IntersectionObserverInit} */ ({ scrollMargin: '1000px' }),
    );
    observer.observe(mark.current);
    return () => observer.disconnect();
  }, [count, hasMore]);

  return (
    <>
      {items.slice(0, count).map(children)}
      {hasMore && <Mark ref={mark} aria-hidden className="h-px shrink-0" />}
    </>
  );
}
