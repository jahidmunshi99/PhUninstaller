/** @file The Leftovers, Cleanup and Extensions screens: look, choose, and go on to the review. */
import {
  BrushCleaning,
  ChevronRight,
  CircleAlert,
  CircleCheck,
  FolderSearch,
  LoaderCircle,
  Puzzle,
  RotateCw,
} from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Checkbox } from '../../components/Checkbox.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { addSizes, formatDay, formatMoment, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';
import { BrowserList } from './BrowserList.jsx';
import { reasonText } from '../../lib/reason.js';
import { sizeIn } from './found-list.js';

/** @typedef {import('./found-list.js').FoundGroup} FoundGroup */
/** @typedef {import('./found-list.js').FoundList} FoundList */

const ICONS = { leftovers: FolderSearch, cleanup: BrushCleaning, extensions: Puzzle };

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
export function FoundScreen({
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
  const { phase, groups, browsers, summary } = list;
  const title = t(`nav.${feature}`);

  if (phase === 'idle' || phase === 'looking' || phase === 'failed' || !summary) {
    const state = phase === 'failed' ? 'failed' : phase === 'idle' ? 'idle' : 'looking';
    const icon = { idle: ICONS[feature], looking: LoaderCircle, failed: CircleAlert }[state];
    const code = list.problem ?? 'INTERNAL';
    return (
      <>
        <ScreenHeader title={title} />
        <Notice
          icon={icon}
          title={t(`${feature}.${state}`)}
          action={
            state === 'looking' ? (
              <Button onPress={onStop}>{t('found.stop')}</Button>
            ) : (
              <Button look="primary" onPress={onLook}>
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
      </>
    );
  }

  const items = groups.flatMap((group) => group.items);
  const chosen = items.filter((item) => ticked.has(item.id));
  /**
   * Adds up some items.
   *
   * @param {FoundGroup['items']} some The items.
   * @returns {string} The size as text.
   */
  const sizeOf = (some) => {
    const sizes = some.map((item) => sizeIn(list, item));
    const known = sizes.flatMap((size) => (size ? [size] : []));
    if (known.length < sizes.length) return t('review.measuring');
    return formatSize(addSizes(known), platform);
  };
  const note = t(`found.${phase}`, {
    count: t('found.count', { count: items.length, size: sizeOf(items) }),
    time: list.time ? formatMoment(list.time) : '',
  });
  return (
    <>
      <ScreenHeader title={title} note={note}>
        {phase === 'measuring' ? (
          <Button onPress={onStop}>{t('apps.stop')}</Button>
        ) : (
          <Button onPress={onLook}>
            <RotateCw size={14} aria-hidden />
            {t('found.again')}
          </Button>
        )}
      </ScreenHeader>
      <Holes summary={summary} />
      {items.length === 0 && browsers.length === 0 ? (
        <Notice icon={CircleCheck} title={t(`${feature}.empty`)}>
          <p>{t(`${feature}.emptyText`)}</p>
          {feature === 'cleanup' && <Bin list={list} />}
        </Notice>
      ) : (
        <div className="min-h-0 flex-1 overflow-y-auto border-t pb-8">
          {groups.map((group) => (
            <Group
              key={JSON.stringify(group.kind)}
              group={group}
              list={list}
              ticked={ticked}
              size={sizeOf(group.items)}
              startsOpen={feature !== 'cleanup'}
              onTick={onTick}
            />
          ))}
          <BrowserList browsers={browsers} />
          {feature === 'cleanup' && (
            <div className="text-secondary px-6 pt-4">
              <Bin list={list} />
            </div>
          )}
        </div>
      )}
      {items.length > 0 && (
        <footer className="bg-chrome flex shrink-0 items-center gap-3 border-t px-6 py-3">
          <div className="mr-auto" aria-live="polite">
            <p className="font-semibold tabular-nums">
              {chosen.length === 0
                ? t('found.nothing')
                : t('review.selected', { count: chosen.length, size: sizeOf(chosen) })}
            </p>
            {problem && (
              <p role="alert" className="text-danger text-small">
                {t([`${feature}.problem.${problem}`, `problem.${problem}`])}
              </p>
            )}
          </div>
          <Button look="primary" isDisabled={chosen.length === 0 || isBusy} onPress={onReview}>
            {t('found.review')}
          </Button>
        </footer>
      )}
    </>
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
    <ul className="flex max-h-32 shrink-0 flex-col gap-1 overflow-y-auto px-6 pb-3">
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
 * The size of the bin, because the space comes back only when it is emptied.
 *
 * @param {{ list: FoundList }} props The list.
 * @returns {import('react').ReactElement | null} The sentence, or nothing while it is measured.
 */
function Bin({ list }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  if (!list.bin) return null;
  const key = list.bin.kind === 'unknown' ? 'cleanup.binUnknown' : 'cleanup.bin';
  return <p>{t(key, { context: platform, size: formatSize(list.bin, platform) })}</p>;
}

/**
 * One group with a checkbox for all its items, except where the owner is unknown.
 *
 * @param {{ group: FoundGroup, list: FoundList, ticked: ReadonlySet<string>, size: string, startsOpen: boolean, onTick: (ids: string[], isTicked: boolean) => void }} props
 *   The group, the list it is in, the choice, the size as text, if its items are shown at the start,
 *   and what to do when the choice changes.
 * @returns {import('react').ReactElement} The group.
 */
function Group({ group, list, ticked, size, startsOpen, onTick }) {
  const { t } = useTranslation();
  const [isOpen, setOpen] = useState(startsOpen);
  const { kind, items } = group;
  const category = kind.code === 'cleanup' ? kind.category : null;
  const title = category
    ? t(`cleanup.categories.${category}`)
    : 'name' in kind
      ? kind.name
      : t('leftovers.unknown');
  const text = category
    ? t(`cleanup.afterwards.${category}`)
    : t(`leftovers.why.${kind.code}`, 'date' in kind ? { date: formatDay(kind.date) } : {});
  const ids = items.map((item) => item.id);
  const count = ids.filter((id) => ticked.has(id)).length;
  return (
    <section className="border-b px-6 py-3">
      <div className="flex items-start gap-3">
        {kind.code === 'unknown' ? (
          <span className="w-4 shrink-0" />
        ) : (
          <Checkbox
            aria-label={t('found.all', { name: title })}
            isSelected={count === ids.length}
            isIndeterminate={count > 0 && count < ids.length}
            onChange={() => onTick(ids, count < ids.length)}
          />
        )}
        <button
          type="button"
          aria-expanded={isOpen}
          onClick={() => setOpen(!isOpen)}
          className="focus-ring rounded-control flex min-w-0 flex-1 items-start gap-2 text-left"
        >
          <span className="min-w-0 flex-1">
            <span className="text-strong block font-semibold break-words">{title}</span>
            <span className="text-small text-secondary block">{text}</span>
          </span>
          <span className="text-secondary shrink-0 text-right tabular-nums">
            {t('found.count', { count: items.length, size })}
          </span>
          <ChevronRight
            size={16}
            aria-hidden
            className={`text-secondary mt-0.5 shrink-0 transition-transform ${isOpen ? 'rotate-90' : ''}`}
          />
        </button>
      </div>
      {isOpen && (
        <ul className="mt-2 ml-7 divide-y border-t">
          {items.map((item) => (
            <Item
              key={item.id}
              item={item}
              size={sizeIn(list, item)}
              isTicked={ticked.has(item.id)}
              hasReason={!category && kind.code !== 'unknown'}
              onChange={(isTicked) => onTick([item.id], isTicked)}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

/**
 * One item with its place, its size and why it is listed.
 *
 * @param {{ item: FoundGroup['items'][number], size: import('../../lib/format.js').Size | null, isTicked: boolean, hasReason: boolean, onChange: (isTicked: boolean) => void }} props
 *   The item, its size, if it is chosen, if the group does not say why, and what to do on a change.
 * @returns {import('react').ReactElement} The row.
 */
function Item({ item, size, isTicked, hasReason, onChange }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const facts = [
    hasReason && reasonText(t, item.reason),
    item.needsAdmin && t('review.admin'),
  ].filter(Boolean);
  return (
    <li className="flex items-start gap-3 py-2">
      <Checkbox aria-label={item.place} isSelected={isTicked} onChange={onChange} />
      <div className="min-w-0 flex-1">
        <p className="font-medium break-words">{item.name}</p>
        <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
        {facts.length > 0 && (
          <p className="text-small text-secondary mt-0.5">{facts.join(' · ')}</p>
        )}
      </div>
      <p className="text-secondary shrink-0 text-right tabular-nums">
        {item.kind === 'registry' && t('review.registry')}
        {item.kind === 'file' && (size ? formatSize(size, platform) : t('size.pending'))}
      </p>
    </li>
  );
}
