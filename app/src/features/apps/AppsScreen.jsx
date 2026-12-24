/** @file The list of installed apps. */
import { ArrowDown, ArrowUp, Search, X } from 'lucide-react';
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
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { formatDay, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/**
 * An app as the list shows it.
 *
 * @typedef {object} AppRow
 * @property {string} id Its id from the engine.
 * @property {string} name Its name.
 * @property {string | null} publisher Who made it, if the system recorded it.
 * @property {string | null} version Its version.
 * @property {import('../../lib/format.js').Size} size Its size.
 * @property {string | null} installed The day it was installed, as ISO date.
 * @property {'currentUser' | 'allUsers'} scope For whom it is installed.
 * @property {boolean} isRunning If it is running now.
 */

/** @typedef {import('react-aria-components').SortDescriptor} Sort */

const COLUMNS = /** @type {const} */ ([
  { id: 'name', width: 'w-[33%]' },
  { id: 'publisher', width: 'w-[24%]' },
  { id: 'version', width: 'w-[12%]' },
  { id: 'size', width: 'w-[13%] text-right' },
  { id: 'installed', width: 'w-[18%]' },
]);

/**
 * The apps in a table, with search, sorting and the actions for the selected one.
 *
 * @param {{ apps: AppRow[], hidden: number, onUninstall: (app: AppRow) => void, onOpenFolder: (app: AppRow) => void }} props
 *   The apps, how many system entries are not shown, and the two actions.
 * @returns {import('react').ReactElement} The screen.
 */
export function AppsScreen({ apps, hidden, onUninstall, onOpenFolder }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [search, setSearch] = useState('');
  const [sort, setSort] = useState(
    /** @type {Sort} */ ({ column: 'name', direction: 'ascending' }),
  );
  const [selectedId, setSelectedId] = useState(/** @type {string | null} */ (null));

  const rows = useMemo(() => findAndSort(apps, search, sort), [apps, search, sort]);
  // Only an app that can be seen can be uninstalled.
  const selected = rows.find((app) => app.id === selectedId);

  return (
    <>
      <ScreenHeader
        title={t('nav.apps')}
        note={t('apps.note', {
          apps: t('apps.count', { count: apps.length }),
          hidden: t('apps.hidden', { count: hidden }),
        })}
      >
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
              <p className="text-secondary px-6 py-8">{t('apps.none', { search })}</p>
            )}
          >
            {(app) => (
              <Row
                className="data-hovered:bg-hover data-selected:bg-accent-soft data-focus-visible:outline-accent h-11 -outline-offset-2 outline-transparent data-focus-visible:outline-2 forced-colors:data-selected:outline-2"
                onAction={() => setSelectedId(app.id)}
              >
                <Cell className="py-0 pr-3 pl-6">
                  <span className="flex min-w-0 items-center gap-3">
                    <AppTile name={app.name} />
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
                  {formatSize(app.size, platform)}
                </Cell>
                <Cell className="text-secondary pr-6 pl-3 whitespace-nowrap tabular-nums">
                  {formatDay(app.installed)}
                </Cell>
              </Row>
            )}
          </TableBody>
        </Table>
      </div>

      <footer className="bg-chrome flex min-h-16 shrink-0 items-center gap-3 border-t px-6 py-3">
        {selected ? (
          <>
            <div className="mr-auto min-w-0">
              <p className="truncate font-semibold">{selected.name}</p>
              <p className="text-small text-secondary">
                {t(selected.scope === 'allUsers' ? 'apps.scopeAll' : 'apps.scopeUser')}
                {selected.isRunning && ` · ${t('apps.running')}`}
              </p>
            </div>
            <Button onPress={() => onOpenFolder(selected)}>{t('apps.openFolder')}</Button>
            <Button look="primary" onPress={() => onUninstall(selected)}>
              {t('apps.uninstall')}
            </Button>
          </>
        ) : (
          <p className="text-secondary">{t('apps.choose')}</p>
        )}
      </footer>
    </>
  );
}

/**
 * Finds the apps for a search and puts them in order. Unknown values always come last.
 *
 * @param {AppRow[]} apps All apps.
 * @param {string} search What the user typed.
 * @param {Sort} sort Column and direction.
 * @returns {AppRow[]} The apps to show.
 */
export function findAndSort(apps, search, sort) {
  const wanted = search.trim().toLocaleLowerCase();
  const sign = sort.direction === 'descending' ? -1 : 1;
  /**
   * Reads what an app is sorted by.
   *
   * @param {AppRow} app An app.
   * @returns {string | number | null} The value, or null if it is unknown.
   */
  const value = (app) => {
    if (sort.column === 'size') return app.size.kind === 'unknown' ? null : app.size.bytes;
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
