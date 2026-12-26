/** @file Shows everything a removal would do, before anything happens. */
import { ArrowLeft, ArrowRightToLine, ShieldAlert, Undo2 } from 'lucide-react';
import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Checkbox } from '../../components/Checkbox.jsx';
import { GrowingList } from '../../components/GrowingList.jsx';
import { addSizes, formatSize } from '../../lib/format.js';
import { reasonText } from '../../lib/reason.js';
import { usePlatform } from '../../lib/platform.js';

/**
 * One item of a plan with its size, which is null while it is measured.
 *
 * @typedef {import('../../lib/schemas.js').Plan['items'][number] & { size: import('../../lib/format.js').Size | null }} PlanItem
 */

/**
 * A plan as the screen shows it.
 *
 * @typedef {Omit<import('../../lib/schemas.js').Plan, 'items'> & { items: PlanItem[] }} PlanView
 */

/**
 * The review. What cannot be undone comes first and is named as such. Only ids go back.
 *
 * @param {{ plan: PlanView, icon?: string | undefined, skipsUninstaller?: boolean, onCancel: () => void, onConfirm: (itemIds: string[]) => void }} props
 *   The plan, the icon of the app, if its own uninstaller is left out, and what the two buttons do.
 * @returns {import('react').ReactElement} The screen.
 */
export function ReviewScreen({ plan, icon, skipsUninstaller = false, onCancel, onConfirm }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [ticked, setTicked] = useState(
    () => new Set(plan.items.filter((item) => item.isTicked).map((item) => item.id)),
  );
  const [showsWeak, setShowsWeak] = useState(false);
  const heading = useRef(/** @type {HTMLHeadingElement | null} */ (null));

  // The focus starts on the heading and not on the button, so Enter cannot confirm by accident.
  useEffect(() => heading.current?.focus(), []);

  const { about, appName } = plan;
  const isApp = about === 'app';
  const name = appName || t(`about.${about}.name`);
  // In a scan the user has chosen every item, so none is hidden.
  const weak = isApp ? plan.items.filter((item) => item.confidence === 'weak') : [];
  const others = plan.items.filter((item) => !weak.includes(item));
  const chosen = plan.items.filter((item) => ticked.has(item.id));
  const uninstaller = skipsUninstaller ? null : plan.uninstaller;
  const runsUninstaller = uninstaller !== null && uninstaller.kind !== 'missing';
  const needsAdmin =
    (uninstaller?.kind === 'command' && uninstaller.needsAdmin) ||
    chosen.some((item) => item.needsAdmin);
  const sizes = chosen.flatMap(({ size }) => (size ? [size] : []));
  const size =
    sizes.length < chosen.length ? t('review.measuring') : formatSize(addSizes(sizes), platform);

  const tick = useCallback(
    /** @type {(id: string, isTicked: boolean) => void} */
    (id, isTicked) =>
      setTicked((before) => {
        const next = new Set(before);
        if (isTicked) next.add(id);
        else next.delete(id);
        return next;
      }),
    [],
  );

  /**
   * Draws one item.
   *
   * @param {PlanItem} item The item.
   * @returns {import('react').ReactElement} The row.
   */
  const row = (item) => (
    <Item key={item.id} item={item} isTicked={ticked.has(item.id)} onChange={tick} />
  );

  return (
    <>
      <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-4 pb-8">
        <Button look="quiet" onPress={onCancel} className="-ml-3">
          <ArrowLeft size={16} aria-hidden />
          {t([`about.${about}.review.back`, 'review.back'])}
        </Button>
        <div className="mt-3 mb-6 flex items-center gap-4">
          {isApp && <AppTile name={name} icon={icon} />}
          <h1 ref={heading} tabIndex={-1} className="text-headline font-bold outline-none">
            {t([`about.${about}.review.title`, 'review.title'], { name })}
          </h1>
        </div>

        {skipsUninstaller && (
          <p className="bg-accent-soft rounded-card mb-6 px-4 py-3">{t('review.skips')}</p>
        )}
        <Holes plan={plan} />

        {uninstaller && (
          <section className="card mb-4 px-5 py-4">
            <GroupHeading
              title={t(`review.uninstallers.${uninstaller.kind}`)}
              badge={t('review.oneWay')}
              isOneWay
            />
            {uninstaller.kind !== 'store' && (
              <p className="text-small mt-3 font-mono break-all select-text">
                {uninstaller.command}
              </p>
            )}
            <p className="text-small text-secondary mt-1">
              {t(`review.uninstallerNotes.${uninstaller.kind}`)}
            </p>
          </section>
        )}

        <section className="card px-5 py-4">
          <GroupHeading
            title={t([`about.${about}.review.items`, 'review.items'], { context: platform })}
            badge={t('review.canReturn')}
          />
          <p className="text-small text-secondary mt-3">
            {t([`about.${about}.review.itemsNote`, 'review.itemsNote'], { context: platform })}
          </p>
          <ul className="mt-1 divide-y">
            <GrowingList items={others}>{row}</GrowingList>
          </ul>
          {others.length === 0 && <p className="mt-3">{t('review.nothing')}</p>}
          {weak.length > 0 && (
            <>
              <p className="text-secondary mt-3 flex items-center gap-1">
                {t('review.weak', { count: weak.length })}
                <Button
                  look="quiet"
                  aria-expanded={showsWeak}
                  onPress={() => setShowsWeak(!showsWeak)}
                >
                  {t(showsWeak ? 'review.hideWeak' : 'review.showWeak')}
                </Button>
              </p>
              {showsWeak && (
                <>
                  <p className="text-small text-warning">{t('review.weakNote')}</p>
                  <ul className="mt-1 divide-y">
                    <GrowingList items={weak}>{row}</GrowingList>
                  </ul>
                </>
              )}
            </>
          )}
        </section>
      </div>

      <footer className="bg-pane flex min-h-20 shrink-0 items-center gap-3 border-t px-6 py-3">
        <div className="mr-auto" aria-live="polite">
          <p className="font-semibold tabular-nums">
            {t('review.selected', {
              count: chosen.length,
              size,
            })}
          </p>
          {needsAdmin && (
            <p className="text-small text-secondary">
              {t('review.askAdmin', { context: platform })}
            </p>
          )}
        </div>
        <Button size="large" onPress={onCancel}>
          {t('review.cancel')}
        </Button>
        <Button
          look="primary"
          size="large"
          isDisabled={!runsUninstaller && chosen.length === 0}
          onPress={() => onConfirm(chosen.map((item) => item.id))}
        >
          {needsAdmin && <ShieldAlert size={16} aria-hidden />}
          {t(runsUninstaller || platform === 'macos' ? 'review.confirm' : 'review.move', {
            context: platform,
          })}
        </Button>
      </footer>
    </>
  );
}

/**
 * Says what the plan could not see, so that a short list is not taken for a complete one.
 *
 * @param {{ plan: PlanView }} props The plan.
 * @returns {import('react').ReactElement | null} The lines, or nothing.
 */
function Holes({ plan }) {
  const { t } = useTranslation();
  const { isListComplete, unreadable, refused } = plan;
  if (isListComplete && unreadable.length === 0 && refused === 0) return null;
  return (
    <ul className="mb-6 flex flex-col gap-1">
      {!isListComplete && <li className="text-warning">{t('review.listIncomplete')}</li>}
      {unreadable.map((place) => (
        <li key={place} className="text-warning break-all">
          {t('review.unreadable', { place })}
        </li>
      ))}
      {refused > 0 && <li className="text-secondary">{t('review.refused', { count: refused })}</li>}
    </ul>
  );
}

/**
 * The heading of a group, which always says if the group can be undone.
 *
 * @param {{ title: string, badge: string, isOneWay?: boolean }} props The two texts, and the direction.
 * @returns {import('react').ReactElement} The heading.
 */
function GroupHeading({ title, badge, isOneWay = false }) {
  const Icon = isOneWay ? ArrowRightToLine : Undo2;
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-4 border-b pb-3">
      <h2 className="text-strong font-semibold">{title}</h2>
      <p
        className={`text-small flex items-center gap-1.5 font-medium ${isOneWay ? 'text-warning' : 'text-success'}`}
      >
        <Icon size={16} aria-hidden />
        {badge}
      </p>
    </div>
  );
}

/**
 * One item with its place, its size and the reason why it is listed.
 *
 * @param {{ item: PlanItem, isTicked: boolean, onChange: (id: string, isTicked: boolean) => void }} props
 *   The item, if it is chosen, and what to do when that changes. The function must stay the same.
 * @returns {import('react').ReactElement} The row.
 */
function ItemRow({ item, isTicked, onChange }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  return (
    <li className="flex items-start gap-3 py-2.5">
      <Checkbox
        aria-label={item.place}
        isSelected={isTicked}
        onChange={(isNow) => onChange(item.id, isNow)}
      />
      <div className="min-w-0 flex-1">
        <p className="font-semibold break-words">{item.name}</p>
        <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
        <p className="text-small text-secondary mt-0.5">
          {reasonText(t, item.reason)}
          {item.sharedWith.length > 0 &&
            ` · ${t('review.sharedWith', { apps: item.sharedWith.join(', ') })}`}
          {item.holdsData && ` · ${t('review.holdsData')}`}
          {item.needsAdmin && ` · ${t('review.admin')}`}
        </p>
      </div>
      <p className="text-secondary shrink-0 text-right tabular-nums">
        {item.kind === 'registry' && t('review.registry')}
        {item.kind === 'file' && (item.size ? formatSize(item.size, platform) : t('size.pending'))}
      </p>
    </li>
  );
}

const Item = memo(ItemRow);
