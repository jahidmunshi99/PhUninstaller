/** @file The two sides of a screen: a list on the left, and what is chosen in it on the right. */
import { useTranslation } from 'react-i18next';
import { useExpert } from '../lib/expert.js';
import { Switch } from './Switch.jsx';

/**
 * Draws both sides. In a very narrow window they are below each other.
 *
 * @param {object} props What to show.
 * @param {string} props.title Name of the screen.
 * @param {import('react').ReactNode} [props.actions] Small buttons beside the name.
 * @param {import('react').ReactNode} [props.controls] Search and the like.
 * @param {import('react').ReactNode} [props.note] How much is in the list.
 * @param {import('react').ReactNode} [props.hints] What the list could not see.
 * @param {import('react').ReactNode} props.children The list.
 * @param {import('react').ReactNode} [props.listFooter] The line below the list.
 * @param {import('react').ReactNode} props.detail The right side.
 * @param {import('react').ReactNode} [props.footer] The line below it, with the main button.
 * @returns {import('react').ReactElement} The screen.
 */
export function Panes({
  title,
  actions,
  controls,
  note,
  hints,
  children,
  listFooter,
  detail,
  footer,
}) {
  const { t } = useTranslation();
  const { isExpert, onChange } = useExpert();
  return (
    <div className="flex min-h-0 flex-1 max-[45rem]:flex-col max-[45rem]:overflow-y-auto">
      <div className="bg-pane flex w-[clamp(18.5rem,30vw,26rem)] shrink-0 flex-col border-r max-[45rem]:w-full max-[45rem]:border-r-0 max-[45rem]:border-b">
        <header className="flex shrink-0 flex-col gap-3 px-5 pt-[clamp(1rem,4vh,2.25rem)] pb-3">
          <div className="flex min-h-8 items-center gap-2">
            <h1 className="text-title mr-auto font-bold">{title}</h1>
            {actions}
          </div>
          {controls}
          {note && <div className="text-secondary">{note}</div>}
        </header>
        {/* Safari scrolls with the keyboard only what can have the focus. */}
        <div
          tabIndex={0}
          className="focus-ring flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-3.5 pt-0.5 pb-4 -outline-offset-2 max-[45rem]:max-h-[60vh]"
        >
          {hints}
          {children}
        </div>
        {listFooter && <div className="shrink-0 border-t px-5 py-3">{listFooter}</div>}
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex shrink-0 justify-end px-6 pt-4 pb-3">
          <Switch isSelected={isExpert} onChange={onChange}>
            {t('settings.expert.title')}
          </Switch>
        </div>
        <div
          tabIndex={0}
          className="focus-ring flex min-h-0 flex-1 flex-col overflow-y-auto px-5 pb-5 -outline-offset-2"
        >
          {detail}
        </div>
        {footer && (
          <footer className="flex min-h-20 shrink-0 flex-wrap items-center gap-x-4 gap-y-2 border-t px-5 py-3">
            {footer}
          </footer>
        )}
      </div>
    </div>
  );
}
