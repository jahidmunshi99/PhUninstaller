/** @file The Updates screen: apps with a newer version, and a way to their page. */
import { CircleAlert, CircleCheck, LoaderCircle, RotateCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Facts, HeadCard } from '../../components/Facts.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { SearchBox } from '../../components/SearchBox.jsx';
import { Switch } from '../../components/Switch.jsx';
import { usePlatform } from '../../lib/platform.js';

const ICONS = { idle: undefined, looking: LoaderCircle, failed: CircleAlert };

/** The card with the apps that nobody knows. */
const NOT_CHECKED = 'not checked';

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
  const [search, setSearch] = useState('');
  const [openId, setOpenId] = useState('');
  const [showsCurrent, setShowsCurrent] = useState(false);
  const { phase, updates, summary } = list;
  const title = t('nav.updates');

  if (phase !== 'ready' || !summary) {
    const state = phase === 'ready' ? 'failed' : phase;
    return (
      <Panes
        title={title}
        note={<p>{t(state === 'looking' ? 'found.lookingNote' : 'updates.idleNote')}</p>}
        detail={
          <Notice
            icon={ICONS[state]}
            title={t(`updates.${state}`)}
            action={
              state === 'looking' ? (
                <Button onPress={onStop}>{t('updates.stop')}</Button>
              ) : (
                <Button look="primary" size="large" onPress={onLook}>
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
        }
      >
        {null}
      </Panes>
    );
  }

  const { current, notChecked, failed } = summary;
  const wanted = search.trim().toLocaleLowerCase();
  /**
   * Tells if the search finds a name.
   *
   * @param {{ name: string }} app The app.
   * @returns {boolean} If it is shown.
   */
  const isWanted = ({ name }) => name.toLocaleLowerCase().includes(wanted);
  const shown = updates.filter(isWanted);
  const open = shown.find(({ id }) => id === openId);
  const showsUnknown = openId === NOT_CHECKED && notChecked.length > 0;
  return (
    <Panes
      title={title}
      actions={
        <Button look="quiet" size="icon" aria-label={t('updates.again')} onPress={onLook}>
          <RotateCw size={18} aria-hidden />
        </Button>
      }
      controls={<SearchBox label={t('updates.search')} value={search} onChange={setSearch} />}
      note={
        <p>
          {t('updates.note', { newer: updates.length, count: updates.length + current.length })}
        </p>
      }
      hints={
        failed.length > 0 && (
          <ul className="text-small text-warning flex shrink-0 flex-col gap-1 px-1.5 pb-2">
            {failed.map((source) => (
              <li key={source}>{t(`updates.noAnswer.${source}`)}</li>
            ))}
          </ul>
        )
      }
      listFooter={
        <Switch isSelected={showsCurrent} onChange={setShowsCurrent}>
          {t('updates.showCurrent')}
        </Switch>
      }
      detail={
        open ? (
          <section aria-label={open.name} className="flex flex-col gap-4">
            <HeadCard tile={<AppTile name={open.name} isLarge />} name={open.name}>
              <Facts
                isPlain
                facts={[
                  [t('updates.facts.installed'), open.installed ?? t('apps.unknown')],
                  [t('updates.facts.newest'), open.newest],
                  [t('updates.facts.source'), t(`updates.source.${open.source}`)],
                ]}
              />
            </HeadCard>
            {notOpened === open.id && (
              <p role="alert" className="text-danger">
                {t('updates.notOpened', { name: open.name })}
              </p>
            )}
          </section>
        ) : showsUnknown ? (
          <section className="flex flex-col gap-4">
            <HeadCard name={t('updates.notChecked')}>
              <p className="text-secondary mt-1">{t('updates.notCheckedText')}</p>
            </HeadCard>
            <ul className="card divide-y px-5">
              {notChecked.map((name, index) => (
                <li key={index} className="py-3 font-semibold break-words">
                  {name}
                </li>
              ))}
            </ul>
          </section>
        ) : updates.length === 0 && current.length > 0 ? (
          <Notice icon={CircleCheck} title={t('updates.none')}>
            <p>{t('updates.noneText')}</p>
          </Notice>
        ) : (
          <Notice title={title}>
            <p>{t('updates.about')}</p>
          </Notice>
        )
      }
      footer={
        open && (
          <>
            <p className="text-secondary min-w-40 flex-1">
              {t(open.hasPage ? 'updates.promise' : 'updates.noPage')}
            </p>
            {open.hasPage && (
              <Button
                look="primary"
                size="large"
                aria-label={t('updates.openFor', { name: open.name })}
                onPress={() =>
                  onOpen(open.id).then(
                    () => setNotOpened(''),
                    () => setNotOpened(open.id),
                  )
                }
              >
                {t('updates.open')}
              </Button>
            )}
          </>
        )
      }
    >
      {shown.map(({ id, name, installed, newest }) => (
        <Card
          key={id}
          name={name}
          text={t('updates.versions', { installed: installed ?? '?', newest })}
          isOpen={id === openId}
          onOpen={() => setOpenId(id)}
        />
      ))}
      {shown.length === 0 && (
        <p className="text-secondary px-2 py-4">
          {wanted ? t('found.none', { search }) : t('updates.none')}
        </p>
      )}
      {showsCurrent &&
        current
          .filter(isWanted)
          .map(({ name, version }, index) => (
            <Card
              key={index}
              name={name}
              text={[version, t('updates.upToDate')].filter(Boolean).join(' · ')}
            />
          ))}
      {notChecked.length > 0 && !wanted && (
        <Card
          name={t('updates.notChecked')}
          text={t('updates.apps', { count: notChecked.length })}
          sign="?"
          isOpen={showsUnknown}
          onOpen={() => setOpenId(NOT_CHECKED)}
        />
      )}
    </Panes>
  );
}

/**
 * One card of the list. Without `onOpen` there is nothing more to see.
 *
 * @param {{ name: string, text: string, sign?: string, isOpen?: boolean, onOpen?: () => void }} props
 *   The app, its version, the letter on its tile, if it is chosen, and what chooses it.
 * @returns {import('react').ReactElement} The card.
 */
function Card({ name, text, sign = name, isOpen = false, onOpen }) {
  const content = (
    <>
      <AppTile name={sign} />
      <span className="min-w-0 flex-1">
        <span className="text-strong block truncate font-semibold" title={name}>
          {name}
        </span>
        <span className="text-small text-secondary block truncate tabular-nums">{text}</span>
      </span>
    </>
  );
  if (!onOpen) return <div className="list-card shrink-0">{content}</div>;
  return (
    <button
      type="button"
      aria-current={isOpen || undefined}
      onClick={onOpen}
      className="list-card focus-ring hover:border-control aria-[current]:border-accent aria-[current]:bg-accent-soft shrink-0 forced-colors:aria-[current]:outline-2"
    >
      {content}
    </button>
  );
}
