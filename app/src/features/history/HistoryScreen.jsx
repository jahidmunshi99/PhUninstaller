/** @file Everything that was removed, and the way back. */
import { Undo2 } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { GrowingList } from '../../components/GrowingList.jsx';
import { HeadCard } from '../../components/Facts.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { addSizes, formatMoment, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/** @typedef {import('../../lib/schemas.js').History['entries'][number]} HistoryEntry */

/**
 * The removals, newest first, and the items of the one that is chosen.
 *
 * @param {object} props What to show and do.
 * @param {HistoryEntry[]} props.entries The removals.
 * @param {string | null} [props.openId] The one that is chosen at the start.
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
  const platform = usePlatform();
  const [chosenId, setChosenId] = useState(openId);
  const open = entries.find(({ id }) => id === chosenId);
  return (
    <Panes
      title={t('nav.history')}
      note={<p>{t('history.count', { count: entries.length })}</p>}
      hints={
        (problem || unreadable > 0) && (
          <div className="text-small flex shrink-0 flex-col gap-1 px-1.5 pb-2">
            {problem && (
              <p role="alert" className="text-danger">
                {t(`problem.${problem}`)}
              </p>
            )}
            {unreadable > 0 && (
              <p className="text-warning">{t('history.unreadable', { count: unreadable })}</p>
            )}
          </div>
        )
      }
      detail={
        open ? (
          <Entry
            key={open.id}
            entry={open}
            reasons={reasons}
            isBusy={isBusy}
            onPutBack={(itemIds) => onPutBack(open.id, itemIds)}
            onPurge={(itemIds) => onPurge(open.id, itemIds)}
          />
        ) : (
          <Notice title={t('nav.history')}>
            <p>{t('history.about')}</p>
          </Notice>
        )
      }
    >
      {entries.length === 0 && <p className="text-secondary px-2 py-4">{t('history.empty')}</p>}
      <ul className="flex flex-col gap-2">
        <GrowingList items={entries}>
          {(entry) => {
            const { name, title } = describe(t, entry);
            return (
              <li key={entry.id}>
                <button
                  type="button"
                  aria-current={entry.id === chosenId || undefined}
                  onClick={() => setChosenId(entry.id)}
                  className="list-card focus-ring hover:border-control aria-[current]:border-accent aria-[current]:bg-accent-soft forced-colors:aria-[current]:outline-2"
                >
                  <AppTile name={name} />
                  <span className="min-w-0 flex-1">
                    <span className="text-strong block truncate font-semibold" title={title}>
                      {title}
                    </span>
                    <span className="text-small text-secondary block">
                      {formatMoment(entry.date)}
                    </span>
                    {isReturned(entry) && (
                      <span className="text-small text-success block font-semibold">
                        {t('history.returned')}
                      </span>
                    )}
                  </span>
                  <span className="shrink-0 font-semibold tabular-nums">
                    {formatSize(addSizes(entry.items.map((item) => item.size)), platform)}
                  </span>
                </button>
              </li>
            );
          }}
        </GrowingList>
      </ul>
    </Panes>
  );
}

/**
 * The names of a removal.
 *
 * @param {import('i18next').TFunction} t The texts.
 * @param {HistoryEntry} entry The removal.
 * @returns {{ name: string, title: string }} What it was about, and its headline.
 */
function describe(t, { about, appName }) {
  const name = appName || t(`about.${about}.name`);
  return { name, title: about === 'app' ? name : t(`about.${about}.history`, { name }) };
}

/**
 * Tells if everything of a removal is back.
 *
 * @param {HistoryEntry} entry The removal.
 * @returns {boolean} If nothing is missing any more.
 */
const isReturned = ({ items }) =>
  items.length > 0 && items.every((item) => item.state === 'returned');

/**
 * One removal with its items.
 *
 * @param {{ entry: HistoryEntry, reasons: Record<string, string>, isBusy: boolean, onPutBack: (itemIds: string[]) => void, onPurge: (itemIds: string[]) => void }} props
 *   The removal, why items stayed, if the engine works, and the actions.
 * @returns {import('react').ReactElement} The right side.
 */
function Entry({ entry, reasons, isBusy, onPutBack, onPurge }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const { name, title } = describe(t, entry);
  const inBin = entry.items.filter((item) => item.state === 'moved');
  const kept = inBin.filter((item) => item.isInQuarantine);
  const stayed = entry.items.filter((item) => reasons[item.id]);
  return (
    <section aria-label={title} className="flex flex-col gap-4">
      <HeadCard tile={<AppTile name={name} isLarge />} name={title}>
        <p className="text-secondary mt-1">
          {formatMoment(entry.date)}
          {' · '}
          {t('history.items', {
            count: entry.items.length,
            size: formatSize(addSizes(entry.items.map((item) => item.size)), platform),
          })}
        </p>
        {entry.uninstallerRan && (
          <p className="text-small text-secondary mt-2">{t('history.uninstallerRan')}</p>
        )}
        {entry.wasInterrupted && (
          <p className="text-small text-secondary mt-2">{t('history.interrupted')}</p>
        )}
        {inBin.length > 0 && (
          <Button
            look="primary"
            className="mt-4"
            isDisabled={isBusy}
            onPress={() => onPutBack(inBin.map((item) => item.id))}
          >
            <Undo2 size={16} aria-hidden />
            {inBin.length === entry.items.length
              ? t('history.putAllBack')
              : t('history.putRestBack', { count: inBin.length })}
          </Button>
        )}
        {isReturned(entry) && (
          <p className="text-success mt-3 font-semibold">{t('history.returned')}</p>
        )}
      </HeadCard>
      {stayed.length > 0 && (
        <p role="alert" className="text-warning">
          {t('history.stayed', { count: stayed.length })}
        </p>
      )}
      {kept.length > 0 && (
        <Quarantine
          items={kept}
          isBusy={isBusy}
          onPurge={() => onPurge(kept.map((item) => item.id))}
        />
      )}
      <ul className="card divide-y px-5">
        <GrowingList items={entry.items}>
          {(item) => (
            <li key={item.id} className="flex items-center gap-4 py-3">
              <div className="min-w-0 flex-1">
                <p className="font-semibold break-words">{item.name}</p>
                <p className="text-caption text-secondary font-mono break-all select-text">
                  {item.place}
                </p>
                {reasons[item.id] && (
                  <p className="text-small text-warning mt-0.5">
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
          )}
        </GrowingList>
      </ul>
    </section>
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
    <div className="card flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-5 py-3">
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
