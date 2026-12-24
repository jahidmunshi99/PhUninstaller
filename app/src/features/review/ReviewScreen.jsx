/** @file Shows everything a removal would do, before anything happens. */
import { ArrowLeft, ArrowRightToLine, ShieldAlert, Undo2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Checkbox } from '../../components/Checkbox.jsx';
import { addSizes, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/**
 * One item of a plan.
 *
 * @typedef {object} PlanItem
 * @property {string} id Its id, valid only in this plan.
 * @property {string} name Last part of its place.
 * @property {string} place The whole path or registry key.
 * @property {'file' | 'registry'} kind What it is.
 * @property {{ code: string, value?: string }} reason Why it belongs to the app.
 * @property {'exact' | 'likely' | 'weak'} confidence How sure the engine is.
 * @property {boolean} isTicked If the engine suggests to remove it.
 * @property {boolean} needsAdmin If it needs administrator rights.
 * @property {import('../../lib/format.js').Size} size Its size.
 */

/**
 * A plan as the screen shows it.
 *
 * @typedef {object} PlanView
 * @property {string} id Its id.
 * @property {string} appName The app it removes.
 * @property {{ command: string, needsAdmin: boolean } | null} uninstaller The app's own uninstaller.
 * @property {PlanItem[]} items Everything that was found.
 */

/**
 * The review. What cannot be undone comes first and is named as such. Only ids go back.
 *
 * @param {{ plan: PlanView, onCancel: () => void, onConfirm: (itemIds: string[]) => void }} props
 *   The plan, and what the two buttons do.
 * @returns {import('react').ReactElement} The screen.
 */
export function ReviewScreen({ plan, onCancel, onConfirm }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [ticked, setTicked] = useState(
    () => new Set(plan.items.filter((item) => item.isTicked).map((item) => item.id)),
  );
  const [showsWeak, setShowsWeak] = useState(false);
  const heading = useRef(/** @type {HTMLHeadingElement | null} */ (null));

  // The focus starts on the heading and not on the button, so Enter cannot confirm by accident.
  useEffect(() => heading.current?.focus(), []);

  const weak = plan.items.filter((item) => item.confidence === 'weak');
  const others = plan.items.filter((item) => item.confidence !== 'weak');
  const chosen = plan.items.filter((item) => ticked.has(item.id));
  const needsAdmin = plan.uninstaller?.needsAdmin || chosen.some((item) => item.needsAdmin);

  /**
   * Remembers a choice.
   *
   * @param {string} id The item.
   * @param {boolean} isTicked If it is chosen.
   * @returns {void}
   */
  const tick = (id, isTicked) =>
    setTicked((before) => {
      const next = new Set(before);
      if (isTicked) next.add(id);
      else next.delete(id);
      return next;
    });

  /**
   * Draws one item.
   *
   * @param {PlanItem} item The item.
   * @returns {import('react').ReactElement} The row.
   */
  const row = (item) => (
    <ItemRow
      key={item.id}
      item={item}
      isTicked={ticked.has(item.id)}
      onChange={(value) => tick(item.id, value)}
    />
  );

  return (
    <>
      <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-4 pb-8">
        <Button look="quiet" onPress={onCancel} className="-ml-3">
          <ArrowLeft size={16} aria-hidden />
          {t('review.back')}
        </Button>
        <div className="mt-3 mb-6 flex items-center gap-4">
          <AppTile name={plan.appName} isLarge />
          <h1 ref={heading} tabIndex={-1} className="text-headline font-semibold outline-none">
            {t('review.title', { name: plan.appName })}
          </h1>
        </div>

        {plan.uninstaller && (
          <section className="mb-8">
            <GroupHeading title={t('review.uninstaller')} badge={t('review.oneWay')} isOneWay />
            <p className="text-small mt-3 font-mono break-all select-text">
              {plan.uninstaller.command}
            </p>
            <p className="text-small text-secondary mt-1">{t('review.uninstallerNote')}</p>
          </section>
        )}

        <section>
          <GroupHeading
            title={t('review.items', { context: platform })}
            badge={t('review.canReturn')}
          />
          <p className="text-small text-secondary mt-3">
            {t('review.itemsNote', { context: platform })}
          </p>
          <ul className="mt-1 divide-y">{others.map(row)}</ul>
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
                  <ul className="mt-1 divide-y">{weak.map(row)}</ul>
                </>
              )}
            </>
          )}
        </section>
      </div>

      <footer className="bg-chrome flex shrink-0 items-center gap-3 border-t px-6 py-3">
        <div className="mr-auto" aria-live="polite">
          <p className="font-semibold tabular-nums">
            {t('review.selected', {
              count: chosen.length,
              size: formatSize(addSizes(chosen.map((item) => item.size)), platform),
            })}
          </p>
          {needsAdmin && (
            <p className="text-small text-secondary">
              {t('review.askAdmin', { context: platform })}
            </p>
          )}
        </div>
        <Button onPress={onCancel}>{t('review.cancel')}</Button>
        <Button
          look="primary"
          isDisabled={!plan.uninstaller && chosen.length === 0}
          onPress={() => onConfirm(chosen.map((item) => item.id))}
        >
          {needsAdmin && <ShieldAlert size={16} aria-hidden />}
          {t('review.confirm', { context: platform })}
        </Button>
      </footer>
    </>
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
    <div className="border-control flex flex-wrap items-center justify-between gap-x-4 border-b pb-2">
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
 * @param {{ item: PlanItem, isTicked: boolean, onChange: (isTicked: boolean) => void }} props
 *   The item, if it is chosen, and what to do when that changes.
 * @returns {import('react').ReactElement} The row.
 */
function ItemRow({ item, isTicked, onChange }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  return (
    <li className="flex items-start gap-3 py-2.5">
      <Checkbox aria-label={item.place} isSelected={isTicked} onChange={onChange} />
      <div className="min-w-0 flex-1">
        <p className="font-medium break-words">{item.name}</p>
        <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
        <p className="text-small text-secondary mt-0.5">
          {t(`review.reason.${item.reason.code}`, { value: item.reason.value })}
          {item.needsAdmin && ` · ${t('review.admin')}`}
        </p>
      </div>
      <p className="text-secondary shrink-0 text-right tabular-nums">
        {item.kind === 'registry' ? t('review.registry') : formatSize(item.size, platform)}
      </p>
    </li>
  );
}
