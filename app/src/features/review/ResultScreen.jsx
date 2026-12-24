/** @file Says what a removal did. The first sentence is the whole answer. */
import { CircleAlert, CircleCheck } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { addSizes, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/**
 * What happened to one item.
 *
 * @typedef {object} ResultItem
 * @property {string} id Its id.
 * @property {string} name Last part of its place.
 * @property {string} place The whole path or registry key.
 * @property {import('../../lib/format.js').Size} size Its size.
 * @property {{ code: string, value?: string } | null} left Why it was left in place, or null if it was moved.
 */

/**
 * The result of a removal: what was left in place first, because that is what the user may act on.
 *
 * @param {{ appName: string, items: ResultItem[], onRetry: (itemIds: string[]) => void, onHistory: () => void, onClose: () => void }} props
 *   The app, its items, and what the buttons do.
 * @returns {import('react').ReactElement} The screen.
 */
export function ResultScreen({ appName, items, onRetry, onHistory, onClose }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const heading = useRef(/** @type {HTMLHeadingElement | null} */ (null));
  useEffect(() => heading.current?.focus(), []);

  const left = items.filter((item) => item.left);
  const moved = items.filter((item) => !item.left);
  const headline = left.length > 0 ? 'partly' : moved.length > 0 ? 'done' : 'clean';
  const Icon = left.length > 0 ? CircleAlert : CircleCheck;

  return (
    <>
      <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-10 pb-8">
        <Icon
          size={32}
          strokeWidth={1.5}
          aria-hidden
          className={left.length > 0 ? 'text-warning' : 'text-success'}
        />
        <h1
          ref={heading}
          tabIndex={-1}
          className="text-headline mt-3 max-w-2xl font-semibold outline-none"
        >
          {t(`result.${headline}`, { name: appName, count: left.length })}
        </h1>
        {moved.length > 0 && (
          <p className="text-secondary mt-2">
            {t('result.space', {
              context: platform,
              size: formatSize(addSizes(moved.map((item) => item.size)), platform),
            })}
          </p>
        )}

        {left.length > 0 && (
          <section className="mt-8">
            <div className="border-control flex items-center justify-between border-b pb-2">
              <h2 className="text-strong font-semibold">{t('result.left')}</h2>
              <Button onPress={() => onRetry(left.map((item) => item.id))}>
                {t('result.tryAgain')}
              </Button>
            </div>
            <ul className="divide-y">
              {left.map((item) => (
                <Place key={item.id} item={item}>
                  {item.left && t(`result.why.${item.left.code}`, { value: item.left.value })}
                </Place>
              ))}
            </ul>
          </section>
        )}
        {moved.length > 0 && (
          <section className="mt-8">
            <h2 className="text-strong border-control border-b pb-2 font-semibold">
              {t('result.moved')}
            </h2>
            <ul className="divide-y">
              {moved.map((item) => (
                <Place key={item.id} item={item} />
              ))}
            </ul>
          </section>
        )}
      </div>
      <footer className="bg-chrome flex shrink-0 justify-end gap-3 border-t px-6 py-3">
        <Button onPress={onHistory}>{t('result.history')}</Button>
        <Button look="primary" onPress={onClose}>
          {t('result.close')}
        </Button>
      </footer>
    </>
  );
}

/**
 * One item with its place and perhaps a reason.
 *
 * @param {{ item: ResultItem, children?: import('react').ReactNode }} props The item and the reason.
 * @returns {import('react').ReactElement} The row.
 */
function Place({ item, children }) {
  return (
    <li className="py-2.5">
      <p className="font-medium break-words">{item.name}</p>
      <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
      {children && <p className="text-small mt-0.5">{children}</p>}
    </li>
  );
}
