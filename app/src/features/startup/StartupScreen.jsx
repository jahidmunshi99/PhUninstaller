/** @file The Startup screen: what starts by itself, with a switch for each item. */
import { CircleAlert, CircleCheck, LoaderCircle, RotateCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { Switch } from '../../components/Switch.jsx';
import { openSystemPage } from '../../lib/ipc.js';
import { usePlatform } from '../../lib/platform.js';
import { useStartup } from './useStartup.js';

/** @typedef {import('../../lib/schemas.js').StartupItem} StartupItem */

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
 * Shows the items in two groups: those of the user, and those of all users.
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
  const { phase, items, unreadable } = list;
  const title = t('nav.startup');

  if (phase !== 'ready') {
    const isFailed = phase === 'failed';
    return (
      <>
        <ScreenHeader title={title} />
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
      </>
    );
  }

  const groups = /** @type {const} */ (['currentUser', 'allUsers'])
    .map((scope) => ({ scope, items: items.filter((item) => item.scope === scope) }))
    .filter((group) => group.items.length > 0);
  const note = t('startup.note', {
    items: t('startup.count', { count: items.length }),
    on: items.filter((item) => item.state === 'on').length,
  });
  return (
    <>
      <ScreenHeader title={title} note={note}>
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
        <Button onPress={onRead}>
          <RotateCw size={14} aria-hidden />
          {t('startup.again')}
        </Button>
      </ScreenHeader>
      <div className="flex max-h-40 shrink-0 flex-col gap-1 overflow-y-auto px-6 pb-3">
        <p className="text-secondary max-w-prose">{t('startup.about', { context: platform })}</p>
        <div role="alert" className="text-danger">
          {notSwitched && (
            <p>
              {t('startup.left', {
                name: notSwitched.name,
                why: t(notSwitched.why, { context: platform }),
              })}
            </p>
          )}
          {isNotOpened && <p>{t('startup.notOpened', { context: platform })}</p>}
        </div>
        {unreadable.map((place) => (
          <p key={place} className="text-warning break-all">
            {t('startup.unreadable', { place })}
          </p>
        ))}
      </div>
      {items.length === 0 ? (
        <Notice icon={CircleCheck} title={t('startup.empty')}>
          <p>{t('startup.emptyText')}</p>
        </Notice>
      ) : (
        <div className="min-h-0 flex-1 overflow-y-auto border-t pb-8">
          {groups.map((group) => (
            <section key={group.scope} className="px-6 pt-4">
              <h2 className="text-strong font-semibold">{t(`startup.groups.${group.scope}`)}</h2>
              <ul className="mt-2 divide-y border-y">
                {group.items.map((item) => (
                  <Item
                    key={item.id}
                    item={item}
                    isBusy={isBusy}
                    isSwitching={item.id === busyId}
                    onChange={(isOn) => onSwitch(item, isOn)}
                  />
                ))}
              </ul>
            </section>
          ))}
        </div>
      )}
    </>
  );
}

/**
 * One item with its switch, or with the reason why it has none.
 *
 * @param {{ item: StartupItem, isBusy: boolean, isSwitching: boolean, onChange: (isOn: boolean) => void }} props
 *   The item, if nothing can be switched now, if this one is being switched, and what to do then.
 * @returns {import('react').ReactElement} The row.
 */
function Item({ item, isBusy, isSwitching, onChange }) {
  const { t } = useTranslation();
  const facts = [
    item.app && item.app !== item.name && t('startup.of', { app: item.app }),
    t(item.isAtStart ? `startup.source.${item.source}` : 'startup.onDemand'),
    item.source === 'agent' && item.scope === 'allUsers' && t('startup.onlyYou'),
    item.needsAdmin && !item.fixed && t('startup.admin'),
    item.fixed && t(`startup.fixed.${item.fixed}`),
  ].filter(Boolean);
  return (
    <li className="flex items-start gap-4 py-3">
      <div className="min-w-0 flex-1">
        <p className="font-medium break-words">{item.name}</p>
        {item.command && (
          <p className="text-caption text-secondary font-mono break-all select-text">
            {item.command}
          </p>
        )}
        <p className="text-small text-secondary mt-0.5">{facts.join(' · ')}</p>
        {item.isMissing && <p className="text-small text-warning mt-0.5">{t('startup.missing')}</p>}
      </div>
      <div className="mt-0.5 flex shrink-0 items-center gap-3">
        <span className="text-secondary" aria-hidden={!item.fixed}>
          {t(`startup.state.${isSwitching ? 'switching' : item.state}`)}
        </span>
        {!item.fixed && (
          <Switch
            aria-label={t('startup.switch', { name: item.name })}
            isSelected={item.state === 'on'}
            isDisabled={isBusy}
            onChange={onChange}
          />
        )}
      </div>
    </li>
  );
}
