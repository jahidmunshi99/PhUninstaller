/** @file The list of installed apps. */
import { ArrowDown, ArrowUp, CircleAlert, RotateCw, Search, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  Button as AriaButton,
  Cell,
  Column,
  Input,
  Row,
  SearchField,
  Table,
  TableBody,
  TableHeader,
} from 'react-aria-components';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { formatDay, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';
import { AppDetails } from './AppDetails.jsx';

/** @typedef {import('./app-list.js').AppItem} AppItem */
/** @typedef {import('react-aria-components').SortDescriptor} Sort */

const COLUMNS = /** @type {const} */ ([
  { id: 'name', width: 'w-[33%]' },
  { id: 'publisher', width: 'w-[24%]' },
  { id: 'version', width: 'w-[12%]' },
  { id: 'size', width: 'w-[13%] text-right' },
  { id: 'installed', width: 'w-[18%]' },
]);

/**
 * The apps in a table, with search, sorting and more about the selected one.
 *
 * @param {object} props What to show and do.
 * @param {import('./app-list.js').AppList} props.list The apps and how far the scan is.
 * @param {(appId: string) => Promise<import('../../lib/schemas.js').AppDetails>} props.loadDetails
 *   Asks for more about one app. Must stay the same function.
 * @param {(appId: string) => Promise<unknown>} props.onOpenFolder Shows the folder of an app.
 * @param {() => void} props.onRefresh Reads the list again.
 * @param {() => void} props.onStop Stops measuring.
 * @param {(app: AppItem) => void} [props.onUninstall] Starts the removal. Missing until Phase 4.
 * @param {(app: AppItem) => void} [props.onPreview] Shows what a removal would take.
 * @returns {import('react').ReactElement} The screen.
 */
export function AppsScreen({
  list,
  loadDetails,
  onOpenFolder,
  onRefresh,
  onStop,
  onUninstall,
  onPreview,
}) {
  const { t } = useTranslation();
  const { apps, phase } = list;
  const platform = usePlatform();
  const [search, setSearch] = useState('');
  const [sort, setSort] = useState(
    /** @type {Sort} */ ({ column: 'name', direction: 'ascending' }),
  );
  const [selectedId, setSelectedId] = useState(/** @type {string | null} */ (null));

  const rows = useMemo(() => findAndSort(apps, search, sort), [apps, search, sort]);
  // Only an app that can be seen can be acted on.
  const selected = rows.find((app) => app.id === selectedId);

  const isBusy = phase === 'reading' || phase === 'measuring';

  if (phase === 'failed' || (phase === 'ready' && apps.length === 0)) {
    return (
      <>
        <ScreenHeader title={t('nav.apps')} />
        <Notice
          icon={CircleAlert}
          title={t(list.problem ? 'apps.failed' : 'apps.empty')}
          action={<Button onPress={onRefresh}>{t('broken.again')}</Button>}
        >
          <p>{t(list.problem ? `problem.${list.problem}` : 'apps.emptyText')}</p>
          <Holes list={list} />
        </Notice>
      </>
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
    <>
      <ScreenHeader title={t('nav.apps')} note={note}>
        {/* Read out only when the phase changes, not for every measured app. */}
        <p role="status" className="sr-only">
          {phase === 'measuring' ? count : note}
        </p>
        {isBusy ? (
          <Button onPress={onStop}>{t('apps.stop')}</Button>
        ) : (
          <Button onPress={onRefresh}>
            <RotateCw size={14} aria-hidden />
            {t('apps.refresh')}
          </Button>
        )}
        <SearchField
          aria-label={t('apps.search')}
          value={search}
          onChange={setSearch}
          className="group relative flex items-center"
        >
          <Search size={16} className="text-secondary absolute left-2.5" aria-hidden />
          <Input
            placeholder={t('apps.search')}
            className="focus-ring border-control bg-panel rounded-control placeholder:text-secondary h-8 w-60 border px-8 select-text [&::-webkit-search-cancel-button]:hidden"
          />
          <AriaButton
            aria-label={t('apps.clearSearch')}
            className="focus-ring rounded-control text-secondary absolute right-1 p-1 group-data-empty:hidden"
          >
            <X size={14} aria-hidden />
          </AriaButton>
        </SearchField>
      </ScreenHeader>
      <Holes list={list} />

      <div className="min-h-0 flex-1 overflow-y-auto border-t">
        <Table
          aria-label={t('nav.apps')}
          selectionMode="single"
          selectionBehavior="replace"
          selectedKeys={selected ? [selected.id] : []}
          onSelectionChange={(keys) => setSelectedId(String([...keys][0] ?? '') || null)}
          sortDescriptor={sort}
          onSortChange={setSort}
          className="w-full table-fixed"
        >
          <TableHeader className="bg-panel sticky top-0 z-10">
            {COLUMNS.map(({ id, width }) => (
              <Column
                key={id}
                id={id}
                isRowHeader={id === 'name'}
                allowsSorting
                className={`focus-ring text-small text-secondary border-b px-3 py-2 text-left font-medium first:pl-6 last:pr-6 ${width}`}
              >
                {({ sortDirection }) => (
                  <span className="inline-flex items-center gap-1">
                    {t(`apps.${id}`)}
                    {sortDirection === 'ascending' && <ArrowUp size={12} aria-hidden />}
                    {sortDirection === 'descending' && <ArrowDown size={12} aria-hidden />}
                  </span>
                )}
              </Column>
            ))}
          </TableHeader>
          <TableBody
            items={rows}
            renderEmptyState={() => (
              <p className="text-secondary px-6 py-8">
                {phase === 'reading' ? t('apps.reading') : t('apps.none', { search })}
              </p>
            )}
          >
            {(app) => (
              <Row
                className="data-hovered:bg-hover data-selected:bg-accent-soft data-focus-visible:outline-accent h-11 -outline-offset-2 outline-transparent data-focus-visible:outline-2 forced-colors:data-selected:outline-2"
                onAction={() => setSelectedId(app.id)}
              >
                <Cell className="py-0 pr-3 pl-6">
                  <span className="flex min-w-0 items-center gap-3">
                    <AppTile name={app.name} icon={app.icon} />
                    <span className="truncate font-medium" title={app.name}>
                      {app.name}
                    </span>
                  </span>
                </Cell>
                <Cell className="text-secondary truncate px-3">
                  {app.publisher ?? t('apps.unknown')}
                </Cell>
                <Cell className="text-secondary truncate px-3 tabular-nums">
                  {app.version ?? t('apps.unknown')}
                </Cell>
                <Cell className="px-3 text-right tabular-nums">
                  {app.size ? (
                    formatSize(app.size, platform)
                  ) : (
                    <span className="text-secondary">{t('size.pending')}</span>
                  )}
                </Cell>
                <Cell className="text-secondary pr-6 pl-3 whitespace-nowrap tabular-nums">
                  {formatDay(app.installed)}
                </Cell>
              </Row>
            )}
          </TableBody>
        </Table>
      </div>

      <footer className="bg-chrome flex min-h-16 shrink-0 flex-col justify-center border-t px-6 py-3">
        {selected ? (
          <AppDetails
            key={selected.id}
            app={selected}
            loadDetails={loadDetails}
            onOpenFolder={onOpenFolder}
            {...(onUninstall && { onUninstall })}
            {...(onPreview && { onPreview })}
          />
        ) : (
          <p className="text-secondary">{t('apps.choose')}</p>
        )}
      </footer>
    </>
  );
}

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
    <ul className="text-warning flex shrink-0 flex-col gap-1 px-6 pb-3">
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
      return sign * String(a).localeCompare(String(b), 'en', { numeric: true });
    });
}
