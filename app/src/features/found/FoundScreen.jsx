/** @file The Remaining Files, Cleanup and Extensions screens: look, choose, and go on to the review. */
import {
  BrushCleaning,
  CircleAlert,
  CircleCheck,
  Folder,
  LoaderCircle,
  Puzzle,
  RotateCw,
  Square,
  Trash2,
} from 'lucide-react';
import { memo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Checkbox } from '../../components/Checkbox.jsx';
import { GrowingList } from '../../components/GrowingList.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { SearchBox } from '../../components/SearchBox.jsx';
import { Switch } from '../../components/Switch.jsx';
import { addSizes, formatDay, formatMoment, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';
import { reasonText } from '../../lib/reason.js';
import { BrowserList } from './BrowserList.jsx';
import { sizeIn } from './found-list.js';

/** @typedef {import('./found-list.js').FoundGroup} FoundGroup */
/** @typedef {import('./found-list.js').FoundList} FoundList */

const ICONS = { leftovers: Folder, cleanup: BrushCleaning, extensions: Puzzle };

/** The categories that the engine looks at on every system. */
const EVERYWHERE = {
  leftovers: [],
  cleanup: ['appCaches', 'developer', 'crashReports'],
  extensions: ['installers'],
};
/** Those it looks at on one system only. Others are not shown there, not even as empty. */
const ONLY_ON = {
  windows: { leftovers: [], cleanup: ['temporaryFiles'], extensions: [] },
  macos: {
    leftovers: [],
    cleanup: ['logs'],
    extensions: ['screenSavers', 'settingsPanes', 'plugIns'],
  },
  linux: { leftovers: [], cleanup: [], extensions: [] },
};

/** The two cards that are no group of the engine. */
const BROWSERS = 'browsers';
const BIN = 'bin';

/**
 * Shows what a scan found. Nothing is ticked at the start, and nothing is moved from here.
 *
 * @param {object} props What to show and do.
 * @param {'leftovers' | 'cleanup' | 'extensions'} props.feature Which of the screens it is.
 * @param {FoundList} props.list What was found.
 * @param {ReadonlySet<string>} props.ticked The chosen items.
 * @param {string | null} [props.problem] The code of why there is no review.
 * @param {boolean} [props.isBusy] If a removal is going on, or a review is being made.
 * @param {() => void} props.onLook Starts a scan.
 * @param {() => void} props.onStop Stops it.
 * @param {(ids: string[], isTicked: boolean) => void} props.onTick Changes the choice.
 * @param {() => void} props.onReview Opens the review of the chosen items.
 * @returns {import('react').ReactElement} The screen.
 */
function Screen({
  feature,
  list,
  ticked,
  problem = null,
  isBusy = false,
  onLook,
  onStop,
  onTick,
  onReview,
}) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [openId, setOpenId] = useState('');
  const [search, setSearch] = useState('');
  const { phase, groups, browsers, summary } = list;
  const title = t(`nav.${feature}`);
  const Icon = ICONS[feature];
  const known = [...EVERYWHERE[feature], ...ONLY_ON[platform][feature]];

  if (phase === 'idle' || phase === 'looking' || phase === 'failed' || !summary) {
    const state = phase === 'failed' ? 'failed' : phase === 'idle' ? 'idle' : 'looking';
    const code = list.problem ?? 'INTERNAL';
    const names = known.map((name) => t(`cleanup.categories.${name}`));
    if (feature === 'extensions') names.push(t('extensions.browser.all'));
    return (
      <Panes
        title={title}
        note={<p>{t(state === 'looking' ? 'found.lookingNote' : 'found.idle')}</p>}
        detail={
          <Notice
            icon={{ idle: undefined, looking: LoaderCircle, failed: CircleAlert }[state]}
            title={t(`${feature}.${state}`)}
            action={
              state === 'looking' ? (
                <Button onPress={onStop}>{t('found.stop')}</Button>
              ) : (
                <Button look="primary" size="large" onPress={onLook}>
                  {t(state === 'idle' ? `${feature}.look` : 'broken.again')}
                </Button>
              )
            }
          >
            {state === 'failed' ? (
              <p role="alert">{t([`${feature}.problem.${code}`, `problem.${code}`])}</p>
            ) : (
              <p role="status">
                {state === 'looking' && list.checked > 0
                  ? t('found.checked', { count: list.checked })
                  : t(`${feature}.${state}Text`, { context: platform })}
              </p>
            )}
          </Notice>
        }
      >
        {names.map((name) => (
          <Card key={name} icon={Icon} name={name} text={t('found.notLooked')} />
        ))}
      </Panes>
    );
  }

  /**
   * Adds up some items.
   *
   * @param {FoundGroup['items']} some The items.
   * @returns {string} The size as text.
   */
  const sizeOf = (some) => {
    const sizes = some.map((item) => sizeIn(list, item));
    const measured = sizes.flatMap((size) => (size ? [size] : []));
    if (measured.length < sizes.length) return t('review.measuring');
    return formatSize(addSizes(measured), platform);
  };
  const items = groups.flatMap((group) => group.items);
  const chosen = items.filter((item) => ticked.has(item.id));
  const isEmpty = items.length === 0 && browsers.length === 0;
  const entries = groups.map((group) => ({
    id: JSON.stringify(group.kind),
    group,
    ...describe(t, group),
    ids: group.items.map((item) => item.id),
    hasBox: feature === 'leftovers' && group.kind.code !== 'unknown',
  }));
  const wanted = search.trim().toLocaleLowerCase();
  const shown = entries.filter(({ name, group }) =>
    [name, ...group.items.map((item) => item.name)].some((text) =>
      text.toLocaleLowerCase().includes(wanted),
    ),
  );
  const found = groups.flatMap(({ kind }) => (kind.code === 'cleanup' ? [kind.category] : []));
  const missing = known.filter((name) => !found.some((category) => category === name));
  const open = shown.find(({ id }) => id === openId);
  // Folders with an unknown owner are chosen one at a time, and never with the others.
  const all = shown.flatMap(({ ids, hasBox }) => (hasBox ? ids : []));
  const extensionCount = browsers.reduce((sum, profile) => sum + profile.extensions.length, 0);

  return (
    <Panes
      title={title}
      actions={
        <Button
          look="quiet"
          size="icon"
          aria-label={t(phase === 'measuring' ? 'apps.stop' : 'found.again')}
          onPress={phase === 'measuring' ? onStop : onLook}
        >
          {phase === 'measuring' ? (
            <Square size={16} aria-hidden />
          ) : (
            <RotateCw size={18} aria-hidden />
          )}
        </Button>
      }
      controls={
        feature === 'leftovers' &&
        items.length > 0 && (
          <SearchBox label={t('search.placeholder')} value={search} onChange={setSearch} />
        )
      }
      note={
        <p>
          {t(`found.${phase}`, {
            count: t('found.count', { count: items.length, size: sizeOf(items) }),
            time: list.time ? formatMoment(list.time) : '',
          })}
        </p>
      }
      hints={<Holes summary={summary} />}
      detail={
        open ? (
          <Group
            key={open.id}
            entry={open}
            size={sizeOf(open.group.items)}
            list={list}
            ticked={ticked}
            onTick={onTick}
          />
        ) : openId === BROWSERS && browsers.length > 0 ? (
          <BrowserList browsers={browsers} />
        ) : openId === BIN && list.bin ? (
          <Notice icon={Trash2} title={t('cleanup.binName', { context: platform })}>
            <p>
              {t(list.bin.kind === 'unknown' ? 'cleanup.binUnknown' : 'cleanup.bin', {
                context: platform,
                size: formatSize(list.bin, platform),
              })}
            </p>
          </Notice>
        ) : isEmpty ? (
          <Notice icon={CircleCheck} title={t(`${feature}.empty`)}>
            <p>{t(`${feature}.emptyText`)}</p>
          </Notice>
        ) : (
          <Notice title={title}>
            <p>{t(`${feature}.about`)}</p>
          </Notice>
        )
      }
      footer={
        items.length > 0 && (
          <>
            {feature === 'leftovers' && all.length > 0 && (
              <Switch
                isSelected={all.every((id) => ticked.has(id))}
                onChange={(isTicked) => onTick(all, isTicked)}
              >
                {t('leftovers.selectAll')}
              </Switch>
            )}
            <div className="min-w-32 flex-1" aria-live="polite">
              <p className={chosen.length > 0 ? 'font-semibold tabular-nums' : 'text-secondary'}>
                {chosen.length > 0
                  ? t('review.selected', { count: chosen.length, size: sizeOf(chosen) })
                  : feature !== 'leftovers' && t('found.promise')}
              </p>
              {problem && (
                <p role="alert" className="text-danger text-small">
                  {t([`${feature}.problem.${problem}`, `problem.${problem}`])}
                </p>
              )}
            </div>
            <Button
              look="primary"
              size="large"
              className="ml-auto"
              isDisabled={chosen.length === 0 || isBusy}
              onPress={onReview}
            >
              {t('found.review')}
            </Button>
          </>
        )
      }
    >
      {shown.map(({ id, name, ids, group, hasBox }) => {
        const count = ids.filter((it) => ticked.has(it)).length;
        return (
          <Card
            key={id}
            icon={Icon}
            name={name}
            text={
              count > 0 && !hasBox
                ? t('review.selected', {
                    count,
                    size: sizeOf(group.items.filter((it) => ticked.has(it.id))),
                  })
                : t('found.items', { count: ids.length })
            }
            aside={sizeOf(group.items)}
            isOpen={id === openId}
            onOpen={() => setOpenId(id)}
            box={
              hasBox && (
                <Checkbox
                  aria-label={t('found.all', { name })}
                  isSelected={count === ids.length}
                  isIndeterminate={count > 0 && count < ids.length}
                  onChange={() => onTick(ids, count < ids.length)}
                />
              )
            }
          />
        );
      })}
      {feature === 'extensions' && (
        <Card
          icon={Icon}
          name={t('extensions.browser.all')}
          text={
            extensionCount > 0 ? t('found.items', { count: extensionCount }) : t('found.nothingIn')
          }
          isOpen={openId === BROWSERS}
          onOpen={browsers.length > 0 ? () => setOpenId(BROWSERS) : undefined}
        />
      )}
      {missing.map((name) => (
        <Card
          key={name}
          icon={Icon}
          name={t(`cleanup.categories.${name}`)}
          text={t('found.nothingIn')}
        />
      ))}
      {feature === 'cleanup' && list.bin && (
        <Card
          icon={Trash2}
          name={t('cleanup.binName', { context: platform })}
          text={t('cleanup.binNote')}
          aside={formatSize(list.bin, platform)}
          isOpen={openId === BIN}
          onOpen={() => setOpenId(BIN)}
        />
      )}
      {items.length > 0 && shown.length === 0 && (
        <p className="text-secondary px-2 py-4">{t('found.none', { search })}</p>
      )}
    </Panes>
  );
}

/** Scans in the background draw the window again, and must not draw this screen with it. */
export const FoundScreen = memo(Screen);

/**
 * The name of a group, and why its items are listed or what happens without them.
 *
 * @param {import('i18next').TFunction} t The texts.
 * @param {FoundGroup} group The group.
 * @returns {{ name: string, text: string }} Both texts.
 */
function describe(t, { kind }) {
  if (kind.code === 'cleanup') {
    return {
      name: t(`cleanup.categories.${kind.category}`),
      text: t(`cleanup.afterwards.${kind.category}`),
    };
  }
  return {
    name: 'name' in kind ? kind.name : t('leftovers.unknown'),
    text: t(`leftovers.why.${kind.code}`, 'date' in kind ? { date: formatDay(kind.date) } : {}),
  };
}

/**
 * One card of the list. Without `onOpen` there is nothing to see in it, and it cannot be pressed.
 *
 * @param {{ icon: import('lucide-react').LucideIcon, name: string, text: string, aside?: string, isOpen?: boolean, onOpen?: (() => void) | undefined, box?: import('react').ReactNode }} props
 *   Its sign, name, the line below, its size, if it is open, what opens it, and perhaps a checkbox.
 * @returns {import('react').ReactElement} The card.
 */
function Card({ icon: Icon, name, text, aside = '—', isOpen = false, onOpen, box }) {
  const content = (
    <>
      <Icon
        size={26}
        strokeWidth={1.75}
        aria-hidden
        className={onOpen ? 'text-accent' : 'text-secondary'}
      />
      <span className="min-w-0 flex-1">
        <span className="text-strong block truncate font-semibold" title={name}>
          {name}
        </span>
        <span className="text-small text-secondary block truncate">{text}</span>
      </span>
      <span className="shrink-0 font-semibold tabular-nums">{aside}</span>
    </>
  );
  return (
    <div
      className={`list-card shrink-0 ${isOpen ? 'border-accent bg-accent-soft forced-colors:outline-2' : onOpen ? 'hover:border-control' : ''}`}
    >
      {box}
      {onOpen ? (
        <button
          type="button"
          aria-current={isOpen || undefined}
          onClick={onOpen}
          className="focus-ring rounded-control -my-2.5 flex min-w-0 flex-1 items-center gap-3 self-stretch py-2.5 text-left"
        >
          {content}
        </button>
      ) : (
        content
      )}
    </div>
  );
}

/**
 * Says what the scan could not see or left out.
 *
 * @param {{ summary: NonNullable<FoundList['summary']> }} props What there is to say.
 * @returns {import('react').ReactElement | null} The lines, or nothing.
 */
function Holes({ summary }) {
  const { t } = useTranslation();
  const { openApps, isCertain, unreadable } = summary;
  if (openApps.length === 0 && isCertain && unreadable.length === 0) return null;
  return (
    <ul className="text-small flex shrink-0 flex-col gap-1 px-1.5 pb-3">
      {openApps.length > 0 && (
        <li className="text-secondary">
          {t('cleanup.openApps', { count: openApps.length, apps: openApps.join(', ') })}
        </li>
      )}
      {!isCertain && <li className="text-warning">{t('leftovers.uncertain')}</li>}
      {unreadable.map((place) => (
        <li key={place} className="text-warning break-all">
          {t('review.unreadable', { place })}
        </li>
      ))}
    </ul>
  );
}

/**
 * The right side: one group with all its items.
 *
 * @param {{ entry: { group: FoundGroup, name: string, text: string, ids: string[] }, size: string, list: FoundList, ticked: ReadonlySet<string>, onTick: (ids: string[], isTicked: boolean) => void }} props
 *   The group and its texts, its size, the list it is in, the choice, and what changes it.
 * @returns {import('react').ReactElement} The group.
 */
function Group({ entry, size, list, ticked, onTick }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const { group, name, text, ids } = entry;
  const { kind, items } = group;
  const count = ids.filter((id) => ticked.has(id)).length;
  return (
    <section aria-label={name} className="flex flex-col gap-4">
      <div className="bg-accent-soft rounded-card flex shrink-0 items-start gap-4 border p-5">
        {kind.code === 'cleanup' && (
          <Checkbox
            aria-label={t('found.all', { name })}
            className="mt-1"
            isSelected={count === ids.length}
            isIndeterminate={count > 0 && count < ids.length}
            onChange={() => onTick(ids, count < ids.length)}
          />
        )}
        <div className="min-w-0 flex-1">
          <h2 className="text-title font-bold break-words">{name}</h2>
          <p className="text-secondary mt-1">{text}</p>
        </div>
        <p className="text-strong shrink-0 text-right font-bold tabular-nums">
          {t('found.count', { count: items.length, size })}
        </p>
      </div>
      <ul className="card divide-y px-5">
        <GrowingList items={items}>
          {(item) => {
            const own = sizeIn(list, item);
            return (
              <Item
                key={item.id}
                item={item}
                size={own ? formatSize(own, platform) : t('size.pending')}
                isTicked={ticked.has(item.id)}
                hasReason={kind.code !== 'cleanup' && kind.code !== 'unknown'}
                onTick={onTick}
              />
            );
          }}
        </GrowingList>
      </ul>
    </section>
  );
}

/**
 * One item with its place, its size and why it is listed. A list can have hundreds, so one is drawn
 * again only when it has changed.
 *
 * @param {{ item: FoundGroup['items'][number], size: string, isTicked: boolean, hasReason: boolean, onTick: (ids: string[], isTicked: boolean) => void }} props
 *   The item, its size, if it is chosen, if the group does not say why, and what to do on a change.
 * @returns {import('react').ReactElement} The row.
 */
function ItemRow({ item, size, isTicked, hasReason, onTick }) {
  const { t } = useTranslation();
  const facts = [
    hasReason && reasonText(t, item.reason),
    item.needsAdmin && t('review.admin'),
  ].filter(Boolean);
  return (
    <li className="flex items-start gap-3 py-3">
      <Checkbox
        aria-label={item.place}
        isSelected={isTicked}
        onChange={(isNow) => onTick([item.id], isNow)}
      />
      <div className="min-w-0 flex-1">
        <p className="font-semibold break-words">{item.name}</p>
        <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
        {facts.length > 0 && (
          <p className="text-small text-secondary mt-0.5">{facts.join(' · ')}</p>
        )}
      </div>
      <p className="shrink-0 text-right font-semibold tabular-nums">
        {item.kind === 'registry' ? t('review.registry') : size}
      </p>
    </li>
  );
}

const Item = memo(ItemRow);
