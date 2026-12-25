/** @file A switch for something that is on or off. */
import { Switch as AriaSwitch } from 'react-aria-components';

/**
 * A switch without a visible label. Give it an `aria-label`.
 *
 * @param {Omit<import('react-aria-components').SwitchProps, 'children' | 'className'>} props
 *   Everything React Aria's switch takes.
 * @returns {import('react').ReactElement} The switch.
 */
export function Switch(props) {
  return (
    <AriaSwitch {...props} className="group relative flex shrink-0 items-center">
      <span className="border-control bg-panel group-data-selected:bg-accent group-data-selected:border-accent group-data-focus-visible:outline-accent flex h-5 w-9 items-center rounded-full border p-0.5 outline-2 outline-offset-2 outline-transparent group-data-disabled:opacity-45 forced-colors:group-data-selected:bg-[Highlight]">
        <span className="bg-secondary group-data-selected:bg-panel size-3.5 rounded-full transition-transform group-data-selected:translate-x-4 forced-colors:bg-[ButtonText]" />
      </span>
    </AriaSwitch>
  );
}
