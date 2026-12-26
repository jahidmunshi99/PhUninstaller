/** @file A switch for something that is on or off. */
import { Switch as AriaSwitch } from 'react-aria-components';

/**
 * A switch. The children are its label; without them, give it an `aria-label`.
 *
 * @param {Omit<import('react-aria-components').SwitchProps, 'children' | 'className'> & { children?: import('react').ReactNode }} props
 *   Everything React Aria's switch takes.
 * @returns {import('react').ReactElement} The switch.
 */
export function Switch({ children, ...props }) {
  return (
    <AriaSwitch {...props} className="group relative flex shrink-0 items-center gap-2.5">
      <span className="border-control/60 bg-hover group-data-selected:bg-brand group-data-selected:border-brand group-data-focus-visible:outline-accent flex h-7 w-12 shrink-0 items-center rounded-full border p-0.5 outline-2 outline-offset-2 outline-transparent group-data-disabled:opacity-45 forced-colors:group-data-selected:bg-[Highlight]">
        <span className="bg-on-brand size-5.5 rounded-full shadow-sm transition-transform group-data-selected:translate-x-5 forced-colors:bg-[ButtonText]" />
      </span>
      {children}
    </AriaSwitch>
  );
}
