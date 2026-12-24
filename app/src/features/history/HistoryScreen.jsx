/** @file Everything that was removed, and the way back. */
import { ChevronRight, History, Undo2 } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { addSizes, formatMoment, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/**
 * One item in the history.
 *
 * @typedef {object} HistoryItem
 * @property {string} id Its id.
 * @property {string} name Last part of its place.
 * @property {string} place Where it was, and where it goes back to.
 * @property {import('../../lib/format.js').Size} size Its size.
 * @property {'moved' | 'returned' | 'gone'} state Where it is now.
 */

/**
 * One removal.
 *
 * @typedef {object} HistoryEntry
 * @property {string} id Its id.
 * @property {string} appName The app that was removed.
 * @property {string} date When, as ISO date and time.
 * @property {boolean} uninstallerRan If the app's own uninstaller ran.
 * @property {HistoryItem[]} items What was moved.
 */

/**
 * The removals, newest first. Each one opens to show its items.
 *
 * @param {{ entries: HistoryEntry[], openId?: string | null, onPutBack: (entryId: string, itemIds: string[]) => void }} props
 *   The removals, the one that is open at the start, and what "Put back" does.
 * @returns {import('react').ReactElement} The screen.
 */
export function HistoryScreen({ entries, openId = null, onPutBack }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(openId);
  return (
    <>
      <ScreenHeader
        title={t('nav.history')}
        note={entries.length > 0 ? t('history.note') : undefined}
      />
      {entries.length === 0 ? (
        <Notice icon={History} title={t('history.empty')}>
          <p>{t('history.emptyText')}</p>
        </Notice>
      ) : (
        <ul className="min-h-0 flex-1 divide-y overflow-y-auto border-t">
          {entries.map((entry) => (
            <Entry
              key={entry.id}
              entry={entry}
              isOpen={open === entry.id}
              onToggle={() => setOpen(open === entry.id ? null : entry.id)}
              onPutBack={(itemIds) => onPutBack(entry.id, itemIds)}
            />
          ))}
        </ul>
      )}
    </>
  );
}

/**
 * One removal with its items.
 *
 * @param {{ entry: HistoryEntry, isOpen: boolean, onToggle: () => void, onPutBack: (itemIds: string[]) => void }} props
 *   The removal, if its items are shown, and the two actions.
 * @returns {import('react').ReactElement} The row.
 */
function Entry({ entry, isOpen, onToggle, onPutBack }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const inBin = entry.items.filter((item) => item.state === 'moved');
  const isReturned =
    entry.items.length > 0 && entry.items.every((item) => item.state === 'returned');
  return (
    <li>
      <div className="flex items-center gap-3 px-6 py-3">
        <button
          type="button"
          aria-expanded={isOpen}
          onClick={onToggle}
          className="focus-ring rounded-control flex min-w-0 flex-1 items-center gap-3 text-left"
        >
          <ChevronRight
            size={16}
            aria-hidden
            className={`text-secondary transition-transform ${isOpen ? 'rotate-90' : ''}`}
          />
          <AppTile name={entry.appName} />
          <span className="min-w-0">
            <span className="block truncate font-medium">{entry.appName}</span>
            <span className="text-small text-secondary block">
              {formatMoment(entry.date)}
              {' · '}
              {t('history.items', {
                count: entry.items.length,
                size: formatSize(addSizes(entry.items.map((item) => item.size)), platform),
              })}
            </span>
          </span>
        </button>
        {inBin.length > 0 && (
          <Button onPress={() => onPutBack(inBin.map((item) => item.id))}>
            <Undo2 size={16} aria-hidden />
            {inBin.length === entry.items.length
              ? t('history.putAllBack')
              : t('history.putRestBack', { count: inBin.length })}
          </Button>
        )}
        {isReturned && <span className="text-success font-medium">{t('history.returned')}</span>}
      </div>
      {isOpen && (
        <div className="bg-chrome border-t py-2 pr-6 pl-13">
          {entry.uninstallerRan && (
            <p className="text-small text-secondary py-1.5">{t('history.uninstallerRan')}</p>
          )}
          <ul className="divide-y">
            {entry.items.map((item) => (
              <li key={item.id} className="flex items-center gap-4 py-2">
                <div className="min-w-0 flex-1">
                  <p className="break-words">{item.name}</p>
                  <p className="text-caption text-secondary font-mono break-all select-text">
                    {item.place}
                  </p>
                </div>
                {item.state === 'moved' && (
                  <Button
                    look="quiet"
                    aria-label={`${t('history.putBack')}: ${item.name}`}
                    onPress={() => onPutBack([item.id])}
                  >
                    {t('history.putBack')}
                  </Button>
                )}
                {item.state === 'returned' && (
                  <span className="text-small text-success">{t('history.returned')}</span>
                )}
                {item.state === 'gone' && (
                  <span className="text-small text-secondary">
                    {t('history.gone', { context: platform })}
                  </span>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
    </li>
  );
}
