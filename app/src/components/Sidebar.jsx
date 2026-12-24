/** @file The side bar with all screens. */
import { Settings } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { features } from '../features/index.js';

/** @typedef {import('../lib/schemas.js').FeatureId | 'settings'} ScreenId */

/**
 * Lists the screens: the removing ones on top, History and Settings at the bottom.
 *
 * @param {{ current: ScreenId, onOpen: (screen: ScreenId) => void }} props
 *   The open screen, and what to do when another one is chosen.
 * @returns {import('react').ReactElement} The side bar.
 */
export function Sidebar({ current, onOpen }) {
  const { t } = useTranslation();
  /**
   * Draws one entry.
   *
   * @param {{ id: ScreenId, icon: import('lucide-react').LucideIcon }} entry The entry.
   * @returns {import('react').ReactElement} The entry as a button.
   */
  const entry = ({ id, icon: Icon }) => (
    <li key={id}>
      <button
        type="button"
        title={t(`nav.${id}`)}
        aria-current={current === id ? 'page' : undefined}
        onClick={() => onOpen(id)}
        className="focus-ring rounded-control text-secondary hover:bg-hover aria-[current]:bg-accent-soft aria-[current]:text-primary flex h-9 w-full items-center gap-3 px-3 text-left aria-[current]:font-semibold max-[56.25rem]:justify-center max-[56.25rem]:px-0 forced-colors:aria-[current]:outline-2"
      >
        <Icon
          size={18}
          strokeWidth={1.75}
          aria-hidden
          className={current === id ? 'text-accent' : undefined}
        />
        <span className="max-[56.25rem]:sr-only">{t(`nav.${id}`)}</span>
      </button>
    </li>
  );
  return (
    <nav
      aria-label={t('nav.label')}
      className="bg-chrome flex w-52 shrink-0 flex-col justify-between overflow-y-auto border-r p-3 max-[56.25rem]:w-15"
    >
      <ul className="flex flex-col gap-0.5">
        {features.filter((feature) => feature.id !== 'history').map(entry)}
      </ul>
      <ul className="mt-6 flex flex-col gap-0.5">
        {features.filter((feature) => feature.id === 'history').map(entry)}
        {entry({ id: 'settings', icon: Settings })}
      </ul>
    </nav>
  );
}
