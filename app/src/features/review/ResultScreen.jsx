/** @file Says what a removal did. The first sentence is the whole answer. */
import { CircleAlert, CircleCheck } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { GrowingList } from '../../components/GrowingList.jsx';
import { addSizes, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/** @typedef {import('../../lib/schemas.js').ItemResult} ResultItem */

/**
 * The result of a removal: what was left in place first, because that is what the user may act on.
 *
 * @param {{ about?: import('../../lib/schemas.js').About, appName: string, items: ResultItem[], next: import('../../lib/schemas.js').Plan | null, onNext: () => void, onHistory: () => void, onClose: () => void }} props
 *   What it was about, the app, its items, the plan for what is left, and what the buttons do.
 * @returns {import('react').ReactElement} The screen.
 */
export function ResultScreen({ about = 'app', appName, items, next, onNext, onHistory, onClose }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const heading = useRef(/** @type {HTMLHeadingElement | null} */ (null));
  useEffect(() => heading.current?.focus(), []);

  const left = items.filter((item) => item.left && item.left !== 'gone');
  const gone = items.filter((item) => item.left === 'gone');
  // What is new was found only after the app's own uninstaller ran.
  const found = (next?.items ?? []).filter(
    ({ place }) => !left.some((item) => item.place === place),
  );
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
          className="text-headline mt-3 max-w-2xl font-bold outline-none"
        >
          {t([`about.${about}.result.${headline}`, `result.${headline}`], {
            name: appName,
            count: left.length,
          })}
        </h1>
        {moved.length > 0 && (
          <p className="text-secondary mt-2">
            {t([`about.${about}.result.space`, 'result.space'], {
              context: platform,
              size: formatSize(addSizes(moved.map((item) => item.size)), platform),
            })}
          </p>
        )}

        {found.length > 0 && (
          <div className="bg-accent-soft rounded-card mt-6 flex flex-wrap items-center gap-3 px-4 py-3">
            <p className="min-w-60 flex-1">{t('result.found', { count: found.length })}</p>
            <Button onPress={onNext}>{t('result.review')}</Button>
          </div>
        )}
        {left.length > 0 && (
          <section className="card mt-4 px-5 pt-4 pb-1">
            <div className="flex items-center justify-between border-b pb-3">
              <h2 className="text-strong font-semibold">{t('result.left')}</h2>
              {next && <Button onPress={onNext}>{t('result.tryAgain')}</Button>}
            </div>
            <ul className="divide-y">
              <GrowingList items={left}>
                {(item) => (
                  <Place key={item.id} item={item}>
                    {item.left && t(`why.${item.left}`, { context: platform })}
                  </Place>
                )}
              </GrowingList>
            </ul>
          </section>
        )}
        {moved.length > 0 && (
          <section className="card mt-4 px-5 pt-4 pb-1">
            <h2 className="text-strong border-b pb-3 font-semibold">{t('result.moved')}</h2>
            <ul className="divide-y">
              <GrowingList items={moved}>
                {(item) => <Place key={item.id} item={item} />}
              </GrowingList>
            </ul>
          </section>
        )}
        {gone.length > 0 && (
          <section className="card mt-4 px-5 pt-4 pb-1">
            <h2 className="text-strong border-b pb-3 font-semibold">{t('result.gone')}</h2>
            <ul className="divide-y">
              <GrowingList items={gone}>
                {(item) => <Place key={item.id} item={item} />}
              </GrowingList>
            </ul>
          </section>
        )}
      </div>
      <footer className="bg-pane flex shrink-0 justify-end gap-3 border-t px-6 py-3">
        <Button size="large" onPress={onHistory}>
          {t('result.history')}
        </Button>
        <Button look="primary" size="large" onPress={onClose}>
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
      <p className="font-semibold break-words">{item.name}</p>
      <p className="text-caption text-secondary font-mono break-all select-text">{item.place}</p>
      {children && <p className="text-small mt-0.5">{children}</p>}
    </li>
  );
}
