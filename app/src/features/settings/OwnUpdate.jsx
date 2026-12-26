/** @file The part of the settings about new versions of PhUninstaller, and the line at the start. */
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { SettingCard } from './SettingCard.jsx';
import { Switch } from '../../components/Switch.jsx';
import { getOwnUpdate, openOwnPage } from '../../lib/ipc.js';

/**
 * @typedef {object} OwnCheck
 * @property {'idle' | 'looking' | 'known' | 'failed'} phase How far it is.
 * @property {import('../../lib/schemas.js').OwnUpdate | null} found What GitHub said.
 * @property {import('../../lib/schemas.js').ErrorCode | null} problem Why it failed.
 */

/** @type {OwnCheck} */
export const NOT_ASKED = { phase: 'idle', found: null, problem: null };

/**
 * Asks GitHub once if the user has allowed it, and whenever the button is pressed.
 *
 * @param {boolean} isAllowed If the check at the start is on.
 * @returns {{ check: OwnCheck, look: () => void }} What is known, and a way to ask.
 */
export function useOwnUpdate(isAllowed) {
  const [check, setCheck] = useState(NOT_ASKED);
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
  return { check, look };
}

/**
 * Opens the page with the releases, and says so if that does not work.
 *
 * @returns {import('react').ReactElement} The button.
 */
function OpenPage() {
  const { t } = useTranslation();
  const [isFailed, setFailed] = useState(false);
  return (
    <>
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
      {isFailed && (
        <p role="alert" className="text-danger">
          {t('settings.updates.notOpened')}
        </p>
      )}
    </>
  );
}

/**
 * The line above every screen when there is a newer version.
 *
 * @param {{ version: string, onLater: () => void }} props The version, and what hides the line.
 * @returns {import('react').ReactElement} The line.
 */
export function NewVersion({ version, onLater }) {
  const { t } = useTranslation();
  return (
    <div className="bg-accent-soft flex shrink-0 flex-wrap items-center gap-3 border-b px-6 py-2">
      <p role="status" className="mr-auto">
        {t('settings.updates.newer', { version })}
      </p>
      <OpenPage />
      <Button look="quiet" onPress={onLater}>
        {t('settings.updates.later')}
      </Button>
    </div>
  );
}

/**
 * The switch, and a button to look now.
 *
 * @param {{ version: string, isAllowed: boolean, check: OwnCheck, onChange: (isAllowed: boolean) => void, onLook: () => void }} props
 *   This version, if the check at the start is on, what is known, and what to do.
 * @returns {import('react').ReactElement} Two cards.
 */
export function OwnUpdate({ version, isAllowed, check, onChange, onLook }) {
  const { t } = useTranslation();
  const { phase, found, problem } = check;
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
          <Button onPress={onLook} isPending={phase === 'looking'}>
            {t('settings.updates.now')}
          </Button>
        }
      >
        <div className="flex flex-wrap items-center gap-3">
          <p role="status" className="font-semibold">
            {phase === 'looking' && t('settings.updates.looking')}
            {answer && t(`settings.updates.${answer}`, { version: found?.newest })}
          </p>
          {answer === 'newer' && <OpenPage />}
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
