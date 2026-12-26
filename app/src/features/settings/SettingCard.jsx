/** @file One setting. */

/**
 * A card with a name, what the setting does, and its switch or button on the right.
 *
 * @param {{ title: string, text: string, control: import('react').ReactNode, children?: import('react').ReactNode }} props
 *   The texts, the control, and what else there is to say.
 * @returns {import('react').ReactElement} The card.
 */
export function SettingCard({ title, text, control, children }) {
  return (
    <section className="card flex shrink-0 flex-wrap items-start gap-x-6 gap-y-3 px-5 py-4">
      <div className="flex min-w-48 flex-1 flex-col gap-1">
        <h3 className="text-strong font-semibold">{title}</h3>
        <p className="text-secondary max-w-md select-text">{text}</p>
        {children}
      </div>
      {control}
    </section>
  );
}
