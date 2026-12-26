/** @file The list of installed apps. */
import { CircleAlert, RotateCw, Square } from 'lucide-react';
import { memo, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { GrowingList } from '../../components/GrowingList.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { SearchBox } from '../../components/SearchBox.jsx';
import { formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';
import { moveWithArrows } from '../../lib/arrow-keys.js';
import { AppDetails } from './AppDetails.jsx';

/** @typedef {import('./app-list.js').AppItem} AppItem */
/** @typedef {{ column: string, direction: 'ascending' | 'descending' }} Sort */

/** The ways to sort. What is large or new is more interesting, so it comes first. */
const SORTS = /** @type {const} */ ({
  name: 'ascending',
  publisher: 'ascending',
  size: 'descending',
  installed: 'descending',
});

/** Made once, because comparing hundreds of names without it takes noticeably longer. */
const collator = new Intl.Collator('en', { numeric: true });

/**
 * The apps as cards, with search, sorting and more about the selected one.
 *
 * @param {object} props What to show and do.
 * @param {import('./app-list.js').AppList} props.list The apps and how far the scan is.
 * @param {(appId: string) => Promise<import('../../lib/schemas.js').AppDetails>} props.loadDetails
 *   Asks for more about one app. Must stay the same function.
 * @param {(appId: string) => Promise<unknown>} props.onOpenFolder Shows the folder of an app.
 * @param {() => void} props.onRefresh Reads the list again.
 * @param {() => void} props.onStop Stops measuring.
 * @param {(app: AppItem) => void} props.onUninstall Opens the review of a removal.
 * @returns {import('react').ReactElement} The screen.
 */
function Screen({ list, loadDetails, onOpenFolder, onRefresh, onStop, onUninstall }) {
  const { t } = useTranslation();
  const { apps, phase } = list;
  const [search, setSearch] = useState('');
  const [column, setColumn] = useState(/** @type {keyof typeof SORTS} */ ('name'));
  const [selectedId, setSelectedId] = useState(/** @type {string | null} */ (null));

  const rows = useMemo(
    () => findAndSort(apps, search, { column, direction: SORTS[column] }),
    [apps, search, column],
  );
  // Only an app that can be seen can be acted on.
  const selected = rows.find((app) => app.id === selectedId);

  const isBusy = phase === 'reading' || phase === 'measuring';
  const title = t('nav.apps');

  if (phase === 'failed' || (phase === 'ready' && apps.length === 0)) {
    return (
      <Panes
        title={title}
        detail={
          <Notice
            icon={CircleAlert}
            title={t(list.problem ? 'apps.failed' : 'apps.empty')}
            action={<Button onPress={onRefresh}>{t('broken.again')}</Button>}
          >
            <p>{t(list.problem ? `problem.${list.problem}` : 'apps.emptyText')}</p>
          </Notice>
        }
        hints={<Holes list={list} />}
      >
        {null}
      </Panes>
    );
  }

  const count = t('apps.note', {
    apps: t('apps.count', { count: apps.length }),
    hidden: t('apps.hidden', { count: list.hidden }),
  });
  const note = {
    reading: t('apps.reading'),
    measuring: t('apps.measuring', { note: count, measured: list.measured, count: apps.length }),
    ready: count,
    stopped: t('apps.stopped', { note: count }),
  }[phase];
  return (
    <Panes
      title={title}
      actions={
        <Button
          look="quiet"
          size="icon"
          aria-label={t(isBusy ? 'apps.stop' : 'apps.refresh')}
          onPress={isBusy ? onStop : onRefresh}
        >
          {isBusy ? <Square size={16} aria-hidden /> : <RotateCw size={18} aria-hidden />}
        </Button>
      }
      controls={
        <div className="flex gap-2.5">
          <SearchBox label={t('apps.search')} value={search} onChange={setSearch} />
          <select
            aria-label={t('apps.sort.label')}
            value={column}
            onChange={(event) =>
              setColumn(/** @type {keyof typeof SORTS} */ (event.currentTarget.value))
            }
            className="focus-ring bg-panel rounded-control h-10 w-24 shrink-0 border px-2"
          >
            {Object.keys(SORTS).map((name) => (
              <option key={name} value={name}>
                {t(`apps.sort.${name}`)}
              </option>
            ))}
          </select>
        </div>
      }
      note={
        <>
          <p>{note}</p>
          {/* Read out only when the phase changes, not for every measured app. */}
          <p role="status" className="sr-only">
            {phase === 'measuring' ? count : note}
          </p>
        </>
      }
      hints={<Holes list={list} />}
      detail={
        selected ? (
          <AppDetails
            key={selected.id}
            app={selected}
            loadDetails={loadDetails}
            onOpenFolder={onOpenFolder}
          />
        ) : (
          <Notice title={title}>
            <p>{t('apps.chooseText')}</p>
          </Notice>
        )
      }
      footer={
        selected && (
          <>
            <p className="text-secondary min-w-40 flex-1">{t('apps.promise')}</p>
            <Button look="primary" size="large" onPress={() => onUninstall(selected)}>
              {t('apps.uninstall')}
            </Button>
          </>
        )
      }
    >
      {rows.length === 0 && (
        <p className="text-secondary px-2 py-4">
          {phase === 'reading' ? t('apps.reading') : t('apps.none', { search })}
        </p>
      )}
      <ul aria-label={title} onKeyDown={moveWithArrows} className="flex flex-col gap-2">
        <GrowingList items={rows}>
          {(app, index) => (
            <AppCard
              key={app.id}
              app={app}
              isSelected={app === selected}
              isTabStop={selected ? app === selected : index === 0}
              onSelect={setSelectedId}
            />
          )}
        </GrowingList>
      </ul>
    </Panes>
  );
}

/** Scans in the background draw the window again, and must not draw this screen with it. */
export const AppsScreen = memo(Screen);

/**
 * One app. It is drawn again only when something in it has changed.
 *
 * @param {{ app: AppItem, isSelected: boolean, isTabStop: boolean, onSelect: (id: string) => void }} props
 *   The app, if it is selected, if the Tab key stops here, and what selects it.
 * @returns {import('react').ReactElement} The card.
 */
function Card({ app, isSelected, isTabStop, onSelect }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  return (
    <li>
      <button
        type="button"
        aria-current={isSelected || undefined}
        tabIndex={isTabStop ? 0 : -1}
        onClick={() => onSelect(app.id)}
        className="list-card focus-ring hover:border-control aria-[current]:border-accent aria-[current]:bg-accent-soft forced-colors:aria-[current]:outline-2"
      >
        <AppTile name={app.name} icon={app.icon} />
        <span className="min-w-0 flex-1">
          <span className="text-strong block truncate font-semibold" title={app.name}>
            {app.name}
          </span>
          <span className="text-small text-secondary block truncate">
            {t(app.scope === 'allUsers' ? 'apps.scopeAll' : 'apps.scopeUser')}
          </span>
        </span>
        <span className={`shrink-0 tabular-nums ${app.size ? 'font-semibold' : 'text-secondary'}`}>
          {app.size ? formatSize(app.size, platform) : t('size.pending')}
        </span>
      </button>
    </li>
  );
}

const AppCard = memo(Card);

/**
 * Says what is missing in the list.
 *
 * @param {{ list: import('./app-list.js').AppList }} props The list.
 * @returns {import('react').ReactElement | null} The lines, or nothing if the list is complete.
 */
function Holes({ list }) {
  const { t } = useTranslation();
  const holes = list.failedPlaces.map((place) => t(`apps.placeFailed.${place}`));
  if (list.unreadable > 0) holes.push(t('apps.unreadable', { count: list.unreadable }));
  if (holes.length === 0) return null;
  return (
    <ul className="text-warning text-small flex shrink-0 flex-col gap-1 px-1.5 pb-3">
      {holes.map((hole) => (
        <li key={hole}>{hole}</li>
      ))}
    </ul>
  );
}

/**
 * Finds the apps for a search and puts them in order. Unknown values always come last.
 *
 * @param {AppItem[]} apps All apps.
 * @param {string} search What the user typed.
 * @param {Sort} sort Column and direction.
 * @returns {AppItem[]} The apps to show.
 */
export function findAndSort(apps, search, sort) {
  const wanted = search.trim().toLocaleLowerCase();
  const sign = sort.direction === 'descending' ? -1 : 1;
  /**
   * Reads what an app is sorted by.
   *
   * @param {AppItem} app An app.
   * @returns {string | number | null} The value, or null if it is unknown.
   */
  const value = (app) => {
    if (sort.column === 'size') {
      return !app.size || app.size.kind === 'unknown' ? null : app.size.bytes;
    }
    return app[/** @type {'name' | 'publisher' | 'version' | 'installed'} */ (sort.column)];
  };
  return apps
    .filter((app) =>
      [app.name, app.publisher].some((text) => text?.toLocaleLowerCase().includes(wanted)),
    )
    .sort((one, other) => {
      const [a, b] = [value(one), value(other)];
      if (a === null || b === null) return Number(a === null) - Number(b === null);
      if (typeof a === 'number' && typeof b === 'number') return sign * (a - b);
      return sign * collator.compare(String(a), String(b));
    });
}
