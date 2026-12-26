/** @file Facts about one thing: its head, and a card with names on the left and values on the right. */

/**
 * The blue card on top, with the name and the most important facts.
 *
 * @param {{ tile?: import('react').ReactNode, name: string, aside?: import('react').ReactNode, children?: import('react').ReactNode }} props
 *   The picture, the name, what stands on the right of it, and what stands below.
 * @returns {import('react').ReactElement} The card.
 */
export function HeadCard({ tile, name, aside, children }) {
  return (
    <div className="bg-accent-soft rounded-card flex shrink-0 items-start gap-6 border p-6 max-[60rem]:gap-4 max-[60rem]:p-4">
      {tile}
      <div className="min-w-0 flex-1">
        <div className="flex items-start gap-4">
          <h2 className="text-title mr-auto min-w-0 font-bold break-words">{name}</h2>
          {aside && <p className="text-title shrink-0 font-bold tabular-nums">{aside}</p>}
        </div>
        {children}
      </div>
    </div>
  );
}

/**
 * Names and values, one below the other.
 *
 * @param {{ facts: [name: string, value: import('react').ReactNode][], isPlain?: boolean }} props
 *   The facts, and if they stand without a card of their own.
 * @returns {import('react').ReactElement} The list.
 */
export function Facts({ facts, isPlain = false }) {
  return (
    <dl className={isPlain ? 'mt-3 flex flex-col gap-2' : 'card shrink-0 divide-y px-5 py-1'}>
      {facts.map(([name, value]) => (
        <div key={name} className={`flex items-baseline gap-6 ${isPlain ? '' : 'py-3.5'}`}>
          <dt className={`shrink-0 ${isPlain ? 'text-secondary' : ''}`}>{name}</dt>
          <dd className="ml-auto min-w-0 text-right font-semibold wrap-anywhere select-text">
            {value}
          </dd>
        </div>
      ))}
    </dl>
  );
}
