/** @file The button of the app. */
import { Button as AriaButton } from 'react-aria-components';

const LOOKS = {
  primary:
    'brand-fill bg-brand text-on-brand border-transparent font-semibold data-hovered:brightness-110 data-pressed:brightness-90 forced-colors:border-control',
  danger:
    'bg-danger text-on-accent border-transparent data-hovered:bg-danger/90 data-pressed:bg-danger/80 forced-colors:border-control',
  plain: 'bg-panel text-accent font-semibold data-hovered:bg-hover data-pressed:bg-hover',
  quiet: 'text-accent border-transparent data-hovered:bg-hover data-pressed:bg-hover',
};

const SIZES = {
  normal: 'h-9 px-4 text-body',
  large: 'h-12 px-8 text-strong',
  icon: 'size-8',
};

/**
 * A button. `primary` is for the one main action of a screen, `danger` only for what cannot be
 * undone. An `icon` button has no text and needs an `aria-label`.
 *
 * @param {import('react-aria-components').ButtonProps & { look?: keyof typeof LOOKS, size?: keyof typeof SIZES, className?: string }} props
 *   Everything React Aria's button takes, the look and the size.
 * @returns {import('react').ReactElement} The button.
 */
export function Button({ look = 'plain', size = 'normal', className = '', ...props }) {
  return (
    <AriaButton
      {...props}
      className={`focus-ring rounded-control data-disabled:border-divider data-disabled:bg-hover data-disabled:text-secondary inline-flex shrink-0 items-center justify-center gap-2 border font-medium whitespace-nowrap transition-colors data-disabled:bg-none data-disabled:brightness-100 ${SIZES[size]} ${LOOKS[look]} ${className}`}
    />
  );
}
