/** @file The side bar with all screens. */
import { Settings } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { features } from '../features/index.js';

/** @typedef {import('../lib/schemas.js').FeatureId | 'settings'} ScreenId */

/**
 * Lists the screens, with a sign above each name.
 *
 * @param {{ current: ScreenId, version: string, onOpen: (screen: ScreenId) => void }} props
 *   The open screen, the version of the app, and what to do when another screen is chosen.
 * @returns {import('react').ReactElement} The side bar.
 */
export function Sidebar({ current, version, onOpen }) {
  const { t } = useTranslation();
  /** @type {{ id: ScreenId, icon: import('lucide-react').LucideIcon }[]} */
  const entries = [...features, { id: 'settings', icon: Settings }];
  return (
    <nav
      aria-label={t('nav.label')}
      className="brand-fill bg-brand text-on-brand compact:w-16 flex w-26 shrink-0 flex-col overflow-y-auto pt-[clamp(0.5rem,14vh_-_5.7rem,2rem)] pb-3"
    >
      <ul className="compact:gap-[clamp(0.25rem,3vh,1.25rem)] flex flex-col items-center gap-[clamp(0.75rem,6.7vh_-_2rem,1.5rem)]">
        {entries.map(({ id, icon: Icon }) => (
          <li key={id}>
            <button
              type="button"
              title={t(`nav.${id}`)}
              aria-current={current === id ? 'page' : undefined}
              onClick={() => onOpen(id)}
              className="text-nav compact:size-10 aria-[current]:bg-brand-active aria-[current]:text-on-brand-active hover:not-aria-[current]:bg-on-brand/12 focus-visible:outline-on-brand rounded-card flex size-17.5 flex-col items-center justify-center gap-1 text-center font-semibold -outline-offset-3 outline-transparent focus-visible:outline-2 aria-[current]:focus-visible:outline-current forced-colors:aria-[current]:outline-2"
            >
              <Icon size={22} strokeWidth={1.75} aria-hidden />
              <span className="compact:sr-only">{t(`nav.${id}`)}</span>
            </button>
          </li>
        ))}
      </ul>
      <p className="text-caption mt-auto pt-1 text-center font-medium">
        <span className="text-small hidden font-semibold [@media(min-height:48rem)_and_(min-width:45rem)]:block">
          {t('nav.app')}
        </span>
        {t('nav.version', { version })}
      </p>
    </nav>
  );
}
