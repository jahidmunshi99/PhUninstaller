/** @file The Startup Programs screen: what starts by itself, with a switch for each item. */
import { CircleAlert, CircleCheck, LoaderCircle, RotateCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Facts, HeadCard } from '../../components/Facts.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { SearchBox } from '../../components/SearchBox.jsx';
import { Switch } from '../../components/Switch.jsx';
import { openSystemPage } from '../../lib/ipc.js';
import { usePlatform } from '../../lib/platform.js';
import { useStartup } from './useStartup.js';

/** @typedef {import('../../lib/schemas.js').StartupItem} StartupItem */

const FILTERS = /** @type {const} */ (['all', 'on', 'off']);

/**
 * The screen with the list of the engine.
 *
 * @param {{ isBusy: boolean }} props If a removal is going on, so that nothing can be switched.
 * @returns {import('react').ReactElement} The screen.
 */
export function StartupPage({ isBusy }) {
  const { list, busyId, notSwitched, read, onSwitch } = useStartup();
  return (
    <StartupScreen
      list={list}
      notSwitched={notSwitched}
      isBusy={isBusy}
      busyId={busyId}
      onRead={read}
      onSwitch={onSwitch}
      onSettings={() => openSystemPage('startup')}
    />
  );
}

/**
 * Shows the items, all of them or only those that are on or off.
 *
 * @param {object} props What to show and do.
 * @param {import('./useStartup.js').StartupList} props.list The items.
 * @param {import('./useStartup.js').NotSwitched | null} [props.notSwitched] The last item that was
 *   not switched.
 * @param {boolean} [props.isBusy] If nothing can be switched now.
 * @param {string | null} [props.busyId] The item that is being switched.
 * @param {() => void} props.onRead Reads the list again.
 * @param {(item: StartupItem, isOn: boolean) => void} props.onSwitch Switches an item.
 * @param {() => Promise<unknown>} props.onSettings Opens the page of the system.
 * @returns {import('react').ReactElement} The screen.
 */
export function StartupScreen({
  list,
  notSwitched = null,
  isBusy = false,
  busyId = null,
  onRead,
  onSwitch,
  onSettings,
}) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [isNotOpened, setNotOpened] = useState(false);
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState(/** @type {(typeof FILTERS)[number]} */ ('all'));
  const [openId, setOpenId] = useState('');
  const { phase, items, unreadable } = list;
  const title = t('nav.startup');

  if (phase !== 'ready') {
    const isFailed = phase === 'failed';
    return (
      <Panes
        title={title}
        detail={
          <Notice
            icon={isFailed ? CircleAlert : LoaderCircle}
            title={t(`startup.${phase}`)}
            action={
              isFailed && (
                <Button look="primary" onPress={onRead}>
                  {t('broken.again')}
                </Button>
              )
            }
          >
            {isFailed ? (
              <p role="alert">{t(`problem.${list.problem ?? 'INTERNAL'}`)}</p>
            ) : (
              <p role="status">{t('startup.readingText')}</p>
            )}
          </Notice>
        }
      >
        {null}
      </Panes>
    );
  }

  const wanted = search.trim().toLocaleLowerCase();
  const shown = items.filter(
    (item) =>
      (filter === 'all' || item.state === filter) &&
      [item.name, item.app].some((text) => text?.toLocaleLowerCase().includes(wanted)),
  );
  const open = shown.find((item) => item.id === openId);
  return (
    <Panes
      title={title}
      actions={
        <Button look="quiet" size="icon" aria-label={t('startup.again')} onPress={onRead}>
          <RotateCw size={18} aria-hidden />
        </Button>
      }
      controls={
        <>
          <SearchBox label={t('startup.search')} value={search} onChange={setSearch} />
          <div
            role="group"
            aria-label={t('startup.filter')}
            className="bg-chrome rounded-control flex p-1"
          >
            {FILTERS.map((id) => (
              <button
                key={id}
                type="button"
                aria-pressed={filter === id}
                onClick={() => setFilter(id)}
                className="focus-ring text-secondary aria-pressed:bg-panel aria-pressed:text-primary min-w-0 flex-auto rounded-lg px-1 py-1.5 font-semibold whitespace-nowrap aria-pressed:shadow-sm forced-colors:aria-pressed:outline-2"
              >
                {t(`startup.filters.${id}`)}
              </button>
            ))}
          </div>
        </>
      }
      note={<p>{t('startup.count', { count: shown.length })}</p>}
      hints={
        <div className="text-small flex shrink-0 flex-col gap-1 px-1.5">
          <div role="alert" className="text-danger">
            {notSwitched && (
              <p className="pb-3">
                {t('startup.left', {
                  name: notSwitched.name,
                  why: t(notSwitched.why, { context: platform }),
                })}
              </p>
            )}
          </div>
          {unreadable.map((place) => (
            <p key={place} className="text-warning pb-3 break-all">
              {t('startup.unreadable', { place })}
            </p>
          ))}
        </div>
      }
      detail={
        open ? (
          <Details item={open} />
        ) : (
          <Notice
            icon={items.length === 0 ? CircleCheck : undefined}
            title={items.length === 0 ? t('startup.empty') : title}
            action={
              <Button
                onPress={() =>
                  onSettings().then(
                    () => setNotOpened(false),
                    () => setNotOpened(true),
                  )
                }
              >
                {t('startup.settings')}
              </Button>
            }
          >
            {items.length === 0 && <p>{t('startup.emptyText')}</p>}
            <p>{t('startup.about', { context: platform })}</p>
            {isNotOpened && (
              <p role="alert" className="text-danger">
                {t('startup.notOpened', { context: platform })}
              </p>
            )}
          </Notice>
        )
      }
    >
      {items.length > 0 && shown.length === 0 && (
        <p className="text-secondary px-2 py-4">{t('startup.none')}</p>
      )}
      <ul className="flex flex-col gap-2">
        {shown.map((item) => (
          <Item
            key={item.id}
            item={item}
            isOpen={item.id === openId}
            isBusy={isBusy}
            isSwitching={item.id === busyId}
            onOpen={() => setOpenId(item.id)}
            onChange={(isOn) => onSwitch(item, isOn)}
          />
        ))}
      </ul>
    </Panes>
  );
}

/**
 * One item with its switch, or with a sign that something else decides.
 *
 * @param {{ item: StartupItem, isOpen: boolean, isBusy: boolean, isSwitching: boolean, onOpen: () => void, onChange: (isOn: boolean) => void }} props
 *   The item, if it is chosen, if nothing can be switched now, if this one is being switched, and
 *   what to do.
 * @returns {import('react').ReactElement} The card.
 */
function Item({ item, isOpen, isBusy, isSwitching, onOpen, onChange }) {
  const { t } = useTranslation();
  const facts = [
    t(`startup.kinds.${item.source}`),
    item.needsAdmin && !item.fixed && t('startup.needsAdmin'),
    (item.fixed || item.state === 'unknown') && t(`startup.state.${item.state}`),
    isSwitching && t('startup.state.switching'),
  ].filter(Boolean);
  return (
    <li
      className={`list-card ${isOpen ? 'border-accent bg-accent-soft forced-colors:outline-2' : 'hover:border-control'}`}
    >
      <button
        type="button"
        aria-current={isOpen || undefined}
        onClick={onOpen}
        className="focus-ring rounded-control -my-2.5 min-w-0 flex-1 self-stretch py-2.5 text-left"
      >
        <span className="text-strong block truncate font-semibold" title={item.name}>
          {item.name}
        </span>
        <span className="text-small text-secondary block">{facts.join(' · ')}</span>
        {item.isMissing && (
          <span className="text-small text-warning block">{t('startup.missing')}</span>
        )}
      </button>
      {item.fixed ? (
        <span className="bg-hover text-caption shrink-0 rounded-full px-2.5 py-0.5 font-bold uppercase">
          {t('startup.managed')}
        </span>
      ) : (
        <Switch
          aria-label={t('startup.switch', { name: item.name })}
          isSelected={item.state === 'on'}
          isDisabled={isBusy}
          onChange={onChange}
        />
      )}
    </li>
  );
}

/**
 * Everything about one item.
 *
 * @param {{ item: StartupItem }} props The item.
 * @returns {import('react').ReactElement} The facts.
 */
function Details({ item }) {
  const { t } = useTranslation();
  /** @type {[string, string][]} */
  const facts = [
    [t('startup.facts.command'), item.command ?? t('apps.unknown')],
    [t('startup.facts.app'), item.app ?? t('apps.unknown')],
    [
      t('startup.facts.start'),
      t(item.isAtStart ? `startup.source.${item.source}` : 'startup.onDemand'),
    ],
    [t('startup.facts.scope'), t(`apps.scopes.${item.scope}`)],
  ];
  if (!item.fixed) {
    facts.push([
      t('startup.facts.rights'),
      t(item.needsAdmin ? 'startup.admin' : 'startup.noAdmin'),
    ]);
  }
  return (
    <section aria-label={item.name} className="flex flex-col gap-4">
      <HeadCard name={item.name} aside={t(`startup.state.${item.state}`)}>
        {item.fixed && <p className="text-secondary mt-1">{t(`startup.fixed.${item.fixed}`)}</p>}
        {item.source === 'agent' && item.scope === 'allUsers' && (
          <p className="text-secondary mt-1">{t('startup.onlyYou')}</p>
        )}
        {item.isMissing && <p className="text-warning mt-1">{t('startup.missing')}</p>}
      </HeadCard>
      <Facts facts={facts} />
    </section>
  );
}
