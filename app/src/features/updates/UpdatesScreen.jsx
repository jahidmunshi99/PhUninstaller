/** @file The Updates screen: apps with a newer version, and a way to their page. */
import { CircleAlert, CircleArrowUp, CircleCheck, LoaderCircle, RotateCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { usePlatform } from '../../lib/platform.js';

const ICONS = { idle: CircleArrowUp, looking: LoaderCircle, failed: CircleAlert };

/**
 * Shows what was found out. Apps that nobody knows are never called up to date.
 *
 * @param {object} props What to show and do.
 * @param {import('./useUpdates.js').UpdateList} props.list The answers.
 * @param {() => void} props.onLook Asks the sources.
 * @param {() => void} props.onStop Stops asking.
 * @param {(appId: string) => Promise<unknown>} props.onOpen Opens the page of an app.
 * @returns {import('react').ReactElement} The screen.
 */
export function UpdatesScreen({ list, onLook, onStop, onOpen }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const [notOpened, setNotOpened] = useState('');
  const { phase, updates, summary } = list;
  const title = t('nav.updates');

  if (phase !== 'ready' || !summary) {
    const state = phase === 'ready' ? 'failed' : phase;
    return (
      <>
        <ScreenHeader title={title} />
        <Notice
          icon={ICONS[state]}
          title={t(`updates.${state}`)}
          action={
            state === 'looking' ? (
              <Button onPress={onStop}>{t('updates.stop')}</Button>
            ) : (
              <Button look="primary" onPress={onLook}>
                {t(state === 'idle' ? 'updates.look' : 'broken.again')}
              </Button>
            )
          }
        >
          {state === 'failed' ? (
            <p role="alert">{t(`problem.${list.problem ?? 'INTERNAL'}`)}</p>
          ) : (
            <p role="status">{t(`updates.${state}Text`, { context: platform })}</p>
          )}
        </Notice>
      </>
    );
  }

  const { current, notChecked, failed } = summary;
  const note = t('updates.note', {
    newer: t('updates.count', { count: updates.length }),
    current: t('updates.current', { count: current }),
    unknown: t('updates.unknown', { count: notChecked.length }),
  });
  return (
    <>
      <ScreenHeader title={title} note={note}>
        <Button onPress={onLook}>
          <RotateCw size={14} aria-hidden />
          {t('updates.again')}
        </Button>
      </ScreenHeader>
      <div className="flex shrink-0 flex-col gap-1 px-6 pb-3 empty:hidden">
        {failed.map((source) => (
          <p key={source} className="text-warning">
            {t(`updates.noAnswer.${source}`)}
          </p>
        ))}
        {notOpened && (
          <p role="alert" className="text-danger">
            {t('updates.notOpened', { name: notOpened })}
          </p>
        )}
      </div>
      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto border-t px-6 pb-8">
        {updates.length === 0 && current > 0 && (
          <Notice icon={CircleCheck} title={t('updates.none')}>
            <p>{t('updates.noneText')}</p>
          </Notice>
        )}
        {updates.length > 0 && (
          <ul className="divide-y border-b">
            {updates.map(({ id, name, installed, newest, source, hasPage }) => (
              <li key={id} className="flex items-center gap-4 py-3">
                <div className="min-w-0 flex-1">
                  <p className="font-medium break-words">{name}</p>
                  <p className="tabular-nums">
                    {t('updates.versions', { installed: installed ?? '?', newest })}
                  </p>
                  <p className="text-small text-secondary">{t(`updates.source.${source}`)}</p>
                </div>
                {hasPage ? (
                  <Button
                    aria-label={t('updates.openFor', { name })}
                    onPress={() =>
                      onOpen(id).then(
                        () => setNotOpened(''),
                        () => setNotOpened(name),
                      )
                    }
                  >
                    {t('updates.open')}
                  </Button>
                ) : (
                  <span className="text-secondary">{t('updates.noPage')}</span>
                )}
              </li>
            ))}
          </ul>
        )}
        {notChecked.length > 0 && (
          <section className="pt-5">
            <h2 className="text-strong font-semibold">{t('updates.notChecked')}</h2>
            <p className="text-secondary">{t('updates.notCheckedText')}</p>
            <ul className="mt-2 flex flex-col gap-1">
              {notChecked.map((name, index) => (
                <li key={index} className="break-words">
                  {name}
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
    </>
  );
}
