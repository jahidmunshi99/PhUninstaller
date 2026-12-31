/** @file The part of the settings about new versions of PhUninstaller, and the line at the start. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { SettingCard } from './SettingCard.jsx';
import { Switch } from '../../components/Switch.jsx';
import { cancelJob, getOwnUpdate, installOwnUpdate, openOwnPage } from '../../lib/ipc.js';

/**
 * @typedef {object} OwnCheck
 * @property {'idle' | 'looking' | 'known' | 'failed'} phase How far it is.
 * @property {import('../../lib/schemas.js').OwnUpdate | null} found What GitHub said.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it failed.
 */

/** @type {OwnCheck} */
export const NOT_ASKED = { phase: 'idle', found: null, problem: null };

/**
 * @typedef {object} OwnInstall
 * @property {boolean} isRunning If the new version is being loaded or installed.
 * @property {number | null} percent How much is loaded. 100 while it is installed.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it was not installed.
 */

/** @type {OwnInstall} */
export const NOT_STARTED = { isRunning: false, percent: null, problem: null };

/**
 * @typedef {object} Own
 * @property {OwnCheck} check What is known about newer versions.
 * @property {OwnInstall} install How far the update is.
 * @property {() => void} look Asks for a newer version.
 * @property {() => void} start Loads and installs it.
 * @property {() => void} stop Ends the download.
 */

/**
 * Asks GitHub once if the user has allowed it, and whenever the button is pressed. Installs the new
 * version when the user asks for it.
 *
 * @param {boolean} isAllowed If the check at the start is on.
 * @returns {Own} What is known, and what can be done.
 */
export function useOwnUpdate(isAllowed) {
  const [check, setCheck] = useState(NOT_ASKED);
  const [install, setInstall] = useState(NOT_STARTED);
  const job = useRef(/** @type {Promise<string> | null} */ (null));
  const ask = useCallback(() => {
    getOwnUpdate().then(
      (found) => setCheck({ phase: 'known', found, problem: null }),
      ({ code }) => setCheck({ phase: 'failed', found: null, problem: code }),
    );
  }, []);
  const look = useCallback(() => {
    setCheck({ ...NOT_ASKED, phase: 'looking' });
    ask();
  }, [ask]);
  useEffect(() => {
    if (isAllowed) ask();
  }, [isAllowed, ask]);

  const start = useCallback(() => {
    setInstall({ ...NOT_STARTED, isRunning: true });
    job.current = installOwnUpdate((event) => {
      if (event.type === 'progress') {
        setInstall({ isRunning: true, percent: event.checked, problem: null });
      } else if (event.type === 'failed') {
        setInstall({ ...NOT_STARTED, problem: event.error.code });
      } else if (event.type === 'done' && event.outcome === 'cancelled') {
        setInstall(NOT_STARTED);
      }
      // After "finished" the app closes, so nothing is offered any more.
    });
    job.current.catch(({ code }) => setInstall({ ...NOT_STARTED, problem: code }));
  }, []);
  // If it cannot be stopped, it has ended already.
  const stop = useCallback(() => void job.current?.then(cancelJob).catch(() => {}), []);
  return { check, install, look, start, stop };
}

/**
 * Installs the new version or opens the page with the releases, and says how that goes.
 *
 * @param {{ own: Own }} props What is known, and what can be done.
 * @returns {import('react').ReactElement} The buttons, or how far the update is.
 */
function Install({ own }) {
  const { t } = useTranslation();
  const [isFailed, setFailed] = useState(false);
  const { isRunning, percent, problem } = own.install;
  if (isRunning) {
    const isLoaded = percent === 100;
    return (
      <>
        <p className="tabular-nums">
          {isLoaded
            ? t('settings.updates.installing')
            : percent === null
              ? t('settings.updates.loading')
              : t('settings.updates.loaded', { percent })}
        </p>
        {!isLoaded && <Button onPress={own.stop}>{t('settings.updates.stop')}</Button>}
      </>
    );
  }
  return (
    <>
      <Button look="primary" onPress={own.start}>
        {t('settings.updates.install')}
      </Button>
      <Button
        onPress={() =>
          openOwnPage().then(
            () => setFailed(false),
            () => setFailed(true),
          )
        }
      >
        {t('settings.updates.open')}
      </Button>
      {(problem || isFailed) && (
        <p role="alert" className="text-danger">
          {isFailed ? t('settings.updates.notOpened') : t(`problem.${problem}`)}
        </p>
      )}
    </>
  );
}

/**
 * The line above every screen when there is a newer version.
 *
 * @param {{ version: string, own: Own, onLater: () => void }} props The version, what can be done,
 *   and what hides the line.
 * @returns {import('react').ReactElement} The line.
 */
export function NewVersion({ version, own, onLater }) {
  const { t } = useTranslation();
  return (
    <div className="bg-accent-soft flex shrink-0 flex-wrap items-center gap-3 border-b px-6 py-2">
      <p role="status" className="mr-auto">
        {t('settings.updates.newer', { version })}
      </p>
      <Install own={own} />
      {!own.install.isRunning && (
        <Button look="quiet" onPress={onLater}>
          {t('settings.updates.later')}
        </Button>
      )}
    </div>
  );
}

/**
 * The switch, and a button to look now.
 *
 * @param {{ version: string, isAllowed: boolean, own: Own, onChange: (isAllowed: boolean) => void }} props
 *   This version, if the check at the start is on, what is known, and what to do.
 * @returns {import('react').ReactElement} Two cards.
 */
export function OwnUpdate({ version, isAllowed, own, onChange }) {
  const { t } = useTranslation();
  const { phase, found, problem } = own.check;
  const answer = found && (found.isNewer ? 'newer' : found.newest === null ? 'none' : 'current');
  return (
    <>
      <SettingCard
        title={t('settings.updates.label')}
        text={t('settings.updates.text')}
        control={
          <Switch
            aria-label={t('settings.updates.label')}
            isSelected={isAllowed}
            onChange={onChange}
          />
        }
      />
      <SettingCard
        title={t('settings.updates.title')}
        text={`${t('settings.version', { version })}. ${t('settings.license')}`}
        control={
          <Button
            onPress={own.look}
            isPending={phase === 'looking'}
            isDisabled={own.install.isRunning}
          >
            {t('settings.updates.now')}
          </Button>
        }
      >
        <div className="flex flex-wrap items-center gap-3">
          <p role="status" className="font-semibold">
            {phase === 'looking' && t('settings.updates.looking')}
            {answer && t(`settings.updates.${answer}`, { version: found?.newest })}
          </p>
          {answer === 'newer' && <Install own={own} />}
        </div>
        {problem && (
          <p role="alert" className="text-danger">
            {t(`problem.${problem}`)}
          </p>
        )}
      </SettingCard>
    </>
  );
}
