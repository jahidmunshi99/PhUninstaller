/** @file The picture of an app in a list. */

/**
 * Stands in for the icon of an app: its first letter on a quiet tile. The real icons come with the
 * app list in Phase 2.
 *
 * @param {{ name: string, isLarge?: boolean }} props The name of the app, and if the tile is large.
 * @returns {import('react').ReactElement} The tile.
 */
export function AppTile({ name, isLarge = false }) {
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
