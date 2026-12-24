/** @file The top of a screen. */

/**
 * The title of a screen, a line below it and controls on the right.
 *
 * @param {{ title: string, note?: string, children?: import('react').ReactNode }} props
 *   The title, the line and the controls.
 * @returns {import('react').ReactElement} The top of the screen.
 */
export function ScreenHeader({ title, note, children }) {
  return (
    <header className="flex shrink-0 flex-wrap items-end gap-x-4 gap-y-3 px-6 pt-5 pb-4">
      <div className="mr-auto">
        <h1 className="text-title font-semibold">{title}</h1>
        {note && <p className="text-small text-secondary">{note}</p>}
      </div>
      {children}
    </header>
  );
}
