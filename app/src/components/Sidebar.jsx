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
      className="brand-fill bg-brand text-on-brand flex w-30 shrink-0 flex-col overflow-y-auto px-2.5 pt-[clamp(0.5rem,6vh_-_1.6rem,2rem)] pb-3 max-[45rem]:w-16 max-[45rem]:px-1.5"
    >
      <ul className="flex flex-col gap-[clamp(0.375rem,3vh_-_0.55rem,0.875rem)]">
        {entries.map(({ id, icon: Icon }) => (
          <li key={id}>
            <button
              type="button"
              title={t(`nav.${id}`)}
              aria-current={current === id ? 'page' : undefined}
              onClick={() => onOpen(id)}
              className="text-small aria-[current]:bg-brand-active aria-[current]:text-on-brand-active hover:not-aria-[current]:bg-on-brand/12 focus-visible:outline-on-brand rounded-card flex w-full flex-col items-center gap-1 px-1 py-[clamp(0.25rem,1.1vh,0.625rem)] text-center leading-4 font-semibold -outline-offset-3 outline-transparent focus-visible:outline-2 aria-[current]:focus-visible:outline-current forced-colors:aria-[current]:outline-2"
            >
              <Icon
                size={22}
                strokeWidth={1.75}
                aria-hidden
                className="size-[clamp(1.125rem,2.8vh,1.375rem)]"
              />
              <span className="max-[45rem]:sr-only">{t(`nav.${id}`)}</span>
            </button>
          </li>
        ))}
      </ul>
      <p className="text-small mt-auto pt-3 text-center font-semibold max-[45rem]:hidden">
        {t('nav.app')}
        <span className="text-caption block font-medium">{t('nav.version', { version })}</span>
      </p>
    </nav>
  );
}
