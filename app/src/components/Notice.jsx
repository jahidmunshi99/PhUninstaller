/** @file A message in the middle of a screen or of its right side. */
import { LoaderCircle } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Mark } from './Mark.jsx';

/**
 * Says what is going on, and what can be done.
 *
 * @param {{ icon?: import('lucide-react').LucideIcon, title: string, children: import('react').ReactNode, action?: import('react').ReactNode, isScreen?: boolean }} props
 *   The sign, or none for that of the app, the headline, the text and perhaps a button. A message
 *   that is the whole screen has its main heading, and the focus starts there.
 * @returns {import('react').ReactElement} The message.
 */
export function Notice({ icon: Icon, title, children, action, isScreen = false }) {
  const heading = useRef(/** @type {HTMLHeadingElement | null} */ (null));
  useEffect(() => {
    if (isScreen) heading.current?.focus();
  }, [isScreen]);
  const Heading = isScreen ? 'h1' : 'h2';
  return (
    <div className="m-auto flex max-w-lg flex-col items-center gap-3 p-6 text-center">
      {Icon ? (
        <Icon
          size={48}
          strokeWidth={1.25}
          className={`text-accent mb-2 ${Icon === LoaderCircle ? 'animate-spin' : ''}`}
          aria-hidden
        />
      ) : (
        <Mark />
      )}
      <Heading
        ref={heading}
        tabIndex={isScreen ? -1 : undefined}
        className="text-headline font-bold outline-none"
      >
        {title}
      </Heading>
      <div className="text-secondary text-strong flex flex-col gap-2">{children}</div>
      {action && <div className="mt-3">{action}</div>}
    </div>
  );
}
