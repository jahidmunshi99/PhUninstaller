/** @file Draws a long list piece by piece, because thousands of rows at once would stop the window. */
import { useEffect, useRef, useState } from 'react';

const STEP = 100;

/**
 * Draws the first items, and more as soon as the end comes near. Put it into the list element. It
 * adds nothing around the items, only an empty marker after them. Totals, search and "all" must use
 * the full array and not what is drawn.
 *
 * @template T
 * @param {{ items: T[], children: (item: T, index: number) => import('react').ReactNode, as?: 'li' | 'div' }} props
 *   All items, what draws one, and the element of the marker.
 * @returns {import('react').ReactElement} The items that are drawn so far.
 */
export function GrowingList({ items, children, as: Marker = 'li' }) {
  const [count, setCount] = useState(STEP);
  const marker = useRef(/** @type {any} */ (null));
  const hasMore = count < items.length;
  useEffect(() => {
    if (!hasMore) return undefined;
    const observer = new IntersectionObserver(
      (entries) => entries.some((entry) => entry.isIntersecting) && setCount((it) => it + STEP),
      { rootMargin: '1500px' },
    );
    observer.observe(marker.current);
    // It tells only about changes, so it starts again after each piece.
    return () => observer.disconnect();
  }, [hasMore, count]);
  return (
    <>
      {items.slice(0, count).map(children)}
      {hasMore && <Marker ref={marker} aria-hidden className="h-px shrink-0" />}
    </>
  );
}
