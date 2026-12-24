/** @file A checkbox with its own label area. */
import { Check, Minus } from 'lucide-react';
import { Checkbox as AriaCheckbox } from 'react-aria-components';

/**
 * A checkbox. The children are its label.
 *
 * @param {Omit<import('react-aria-components').CheckboxProps, 'children' | 'className'> & { children?: import('react').ReactNode, className?: string }} props
 *   Everything React Aria's checkbox takes.
 * @returns {import('react').ReactElement} The checkbox.
 */
export function Checkbox({ children, className = '', ...props }) {
  return (
    <AriaCheckbox {...props} className={`group relative flex items-start gap-3 ${className}`}>
      {({ isIndeterminate, isSelected }) => (
        <>
          <span className="border-control group-data-selected:bg-accent group-data-selected:border-accent group-data-indeterminate:bg-accent group-data-indeterminate:border-accent text-on-accent group-data-focus-visible:outline-accent mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-[4px] border outline-2 outline-offset-2 outline-transparent">
            {isIndeterminate ? (
              <Minus size={12} strokeWidth={3} aria-hidden />
            ) : (
              isSelected && <Check size={12} strokeWidth={3} aria-hidden />
            )}
          </span>
          {children}
        </>
      )}
    </AriaCheckbox>
  );
}
