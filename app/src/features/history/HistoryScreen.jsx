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

/** @typedef {import('../../lib/schemas.js').History['entries'][number]} HistoryEntry */

/**
 * The removals, newest first. Each one opens to show its items.
 *
 * @param {object} props What to show and do.
 * @param {HistoryEntry[]} props.entries The removals.
 * @param {string | null} [props.openId] The one that is open at the start.
 * @param {number} [props.unreadable] How many could not be read.
 * @param {Record<string, string>} [props.reasons] Why items could not be put back, by their ids.
 * @param {string | null} [props.problem] The code of the last problem.
 * @param {boolean} [props.isBusy] If the engine is working.
 * @param {(entryId: string, itemIds: string[]) => void} props.onPutBack Puts items back.
 * @param {(entryId: string, itemIds: string[]) => void} props.onPurge Deletes items for good.
 * @returns {import('react').ReactElement} The screen.
 */
export function HistoryScreen({
  entries,
  openId = null,
  unreadable = 0,
  reasons = {},
  problem = null,
  isBusy = false,
  onPutBack,
  onPurge,
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(openId);
  return (
    <>
      <ScreenHeader
        title={t('nav.history')}
        note={entries.length > 0 ? t('history.note') : undefined}
      />
      {(problem || unreadable > 0) && (
        <div className="flex flex-col gap-1 px-6 pb-3">
          {problem && (
            <p role="alert" className="text-danger">
              {t(`problem.${problem}`)}
            </p>
          )}
          {unreadable > 0 && (
            <p className="text-warning">{t('history.unreadable', { count: unreadable })}</p>
          )}
        </div>
      )}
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
              reasons={reasons}
              isBusy={isBusy}
              onPutBack={(itemIds) => onPutBack(entry.id, itemIds)}
              onPurge={(itemIds) => onPurge(entry.id, itemIds)}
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
 * @param {{ entry: HistoryEntry, isOpen: boolean, onToggle: () => void, reasons: Record<string, string>, isBusy: boolean, onPutBack: (itemIds: string[]) => void, onPurge: (itemIds: string[]) => void }} props
 *   The removal, if its items are shown, why items stayed, if the engine works, and the actions.
 * @returns {import('react').ReactElement} The row.
 */
function Entry({ entry, isOpen, onToggle, reasons, isBusy, onPutBack, onPurge }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const { about } = entry;
  const name = entry.appName || t(`about.${about}.name`);
  const title = about === 'app' ? name : t(`about.${about}.history`, { name });
  const inBin = entry.items.filter((item) => item.state === 'moved');
  const kept = inBin.filter((item) => item.isInQuarantine);
  const stayed = entry.items.filter((item) => reasons[item.id]);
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
          <AppTile name={name} />
          <span className="min-w-0">
            <span className="block truncate font-medium">{title}</span>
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
          <Button isDisabled={isBusy} onPress={() => onPutBack(inBin.map((item) => item.id))}>
            <Undo2 size={16} aria-hidden />
            {inBin.length === entry.items.length
              ? t('history.putAllBack')
              : t('history.putRestBack', { count: inBin.length })}
          </Button>
        )}
        {isReturned && <span className="text-success font-medium">{t('history.returned')}</span>}
      </div>
      {stayed.length > 0 && !isOpen && (
        <p role="alert" className="text-warning px-6 pb-3 pl-13">
          {t('history.stayed', { count: stayed.length })}
        </p>
      )}
      {isOpen && (
        <div className="bg-chrome border-t py-2 pr-6 pl-13">
          {entry.uninstallerRan && (
            <p className="text-small text-secondary py-1.5">{t('history.uninstallerRan')}</p>
          )}
          {entry.wasInterrupted && (
            <p className="text-small text-secondary py-1.5">{t('history.interrupted')}</p>
          )}
          {kept.length > 0 && (
            <Quarantine
              items={kept}
              isBusy={isBusy}
              onPurge={() => onPurge(kept.map((item) => item.id))}
            />
          )}
          <ul className="divide-y">
            {entry.items.map((item) => (
              <li key={item.id} className="flex items-center gap-4 py-2">
                <div className="min-w-0 flex-1">
                  <p className="break-words">{item.name}</p>
                  <p className="text-caption text-secondary font-mono break-all select-text">
                    {item.place}
                  </p>
                  {reasons[item.id] && (
                    <p role="alert" className="text-small text-warning mt-0.5">
                      {t(`why.${reasons[item.id]}`, { context: platform })}
                    </p>
                  )}
                </div>
                {item.state === 'moved' && (
                  <Button
                    look="quiet"
                    isDisabled={isBusy}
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
                    {t(item.isInQuarantine ? 'history.purged' : 'history.gone', {
                      context: platform,
                    })}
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

/**
 * Says what is kept in the quarantine, and lets the user delete it. The first button only asks.
 *
 * @param {{ items: HistoryEntry['items'], isBusy: boolean, onPurge: () => void }} props
 *   The items, if the engine works, and what deletes them.
 * @returns {import('react').ReactElement} The line.
 */
function Quarantine({ items, isBusy, onPurge }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [isAsking, setAsking] = useState(false);
  const count = items.length;
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 py-1.5">
      <p className="text-small min-w-60 flex-1" role={isAsking ? 'alert' : undefined}>
        {isAsking
          ? t('history.purgeQuestion', { count })
          : t('history.quarantine', {
              count,
              size: formatSize(addSizes(items.map((item) => item.size)), platform),
            })}
      </p>
      {isAsking && (
        <Button
          look="danger"
          isDisabled={isBusy}
          onPress={() => {
            setAsking(false);
            onPurge();
          }}
        >
          {t('history.purgeConfirm')}
        </Button>
      )}
      {/* The same button in the same place, so a double click asks and then keeps. */}
      <Button isDisabled={isBusy} onPress={() => setAsking(!isAsking)}>
        {t(isAsking ? 'history.purgeCancel' : 'history.purge')}
      </Button>
    </div>
  );
}
