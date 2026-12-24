/** @file The picture of an app in a list. */

/**
 * Shows the icon of an app, or its first letter on a quiet tile if there is none.
 *
 * @param {{ name: string, icon?: string | undefined, isLarge?: boolean }} props The name of the
 *   app, its icon as a `data:` address, and if the tile is large.
 * @returns {import('react').ReactElement} The tile.
 */
export function AppTile({ name, icon, isLarge = false }) {
  if (icon) {
    return <img src={icon} alt="" className={`shrink-0 ${isLarge ? 'size-12' : 'size-7'}`} />;
  }
  return (
    <span
      aria-hidden
      className={`bg-accent-soft text-accent flex shrink-0 items-center justify-center font-semibold ${
        isLarge ? 'rounded-card text-title size-12' : 'rounded-control text-small size-7'
      }`}
    >
      {name.charAt(0)}
    </span>
  );
}
