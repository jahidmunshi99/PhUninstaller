/** @file The button of the app. */
import { Button as AriaButton } from 'react-aria-components';

const LOOKS = {
  primary:
    'bg-accent text-on-accent border-transparent data-hovered:bg-accent/90 data-pressed:bg-accent/80 forced-colors:border-control',
  danger:
    'bg-danger text-on-accent border-transparent data-hovered:bg-danger/90 data-pressed:bg-danger/80 forced-colors:border-control',
  plain: 'bg-panel text-primary border-control data-hovered:bg-hover data-pressed:bg-hover',
  quiet: 'text-accent border-transparent data-hovered:bg-hover data-pressed:bg-hover',
};

/**
 * A button. `primary` is for the one main action of a screen, `danger` only for what cannot be
 * undone.
 *
 * @param {import('react-aria-components').ButtonProps & { look?: keyof typeof LOOKS, className?: string }} props
 *   Everything React Aria's button takes, and the look.
 * @returns {import('react').ReactElement} The button.
 */
export function Button({ look = 'plain', className = '', ...props }) {
  return (
    <AriaButton
      {...props}
      className={`focus-ring rounded-control text-body inline-flex h-8 shrink-0 items-center justify-center gap-2 border px-3 font-medium whitespace-nowrap transition-colors data-disabled:opacity-45 ${LOOKS[look]} ${className}`}
    />
  );
}
