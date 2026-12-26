/** @file The picture of an app in a list. */

/**
 * Shows the icon of an app, or its first letter on a quiet tile if there is none.
 *
 * @param {{ name: string, icon?: string | undefined, isLarge?: boolean }} props The name of the
 *   app, its icon as a `data:` address, and if the tile is large.
 * @returns {import('react').ReactElement} The tile.
 */
export function AppTile({ name, icon, isLarge = false }) {
  const size = isLarge ? 'size-28 max-[60rem]:size-16' : 'size-11';
  if (icon) return <img src={icon} alt="" className={`shrink-0 object-contain ${size}`} />;
  return (
    <span
      aria-hidden
      className={`bg-hover text-secondary flex shrink-0 items-center justify-center font-bold ${size} ${
        isLarge ? 'rounded-card text-headline' : 'rounded-control text-strong'
      }`}
    >
      {name.charAt(0)}
    </span>
  );
}
