/** @file A message in the middle of a screen, for lists that are empty, not built or failed. */

/**
 * Says what is going on, and what can be done.
 *
 * @param {{ icon: import('lucide-react').LucideIcon, title: string, children: import('react').ReactNode, action?: import('react').ReactNode }} props
 *   The sign, the headline, the text and perhaps a button.
 * @returns {import('react').ReactElement} The message.
 */
export function Notice({ icon: Icon, title, children, action }) {
  return (
    <div className="m-auto flex max-w-md flex-col items-start gap-3 p-8">
      <Icon size={28} strokeWidth={1.5} className="text-accent" aria-hidden />
      <h2 className="text-title font-semibold">{title}</h2>
      <div className="text-secondary flex flex-col gap-2">{children}</div>
      {action}
    </div>
  );
}
