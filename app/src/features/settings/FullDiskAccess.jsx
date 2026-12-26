/** @file Explains the one permission of macOS that PhUninstaller can use. */
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { getSystemAccess, openSystemPage } from '../../lib/ipc.js';

/**
 * Says if the permission was given, what it is for, and opens the page where it is given. Shows
 * nothing on a system that has no such permission.
 *
 * @returns {import('react').ReactElement | null} The section.
 */
export function FullDiskAccess() {
  const { t } = useTranslation();
  const [access, setAccess] = useState(
    /** @type {import('../../lib/schemas.js').SystemAccess['fullDiskAccess']} */ ('notNeeded'),
  );
  const [isProblem, setProblem] = useState(false);

  const look = useCallback(() => {
    getSystemAccess().then(
      (answer) => setAccess(answer.fullDiskAccess),
      () => setAccess('unknown'),
    );
  }, []);
  useEffect(() => {
    look();
    // The user comes back from the settings of the system.
    window.addEventListener('focus', look);
    return () => window.removeEventListener('focus', look);
  }, [look]);

  if (access === 'notNeeded') return null;
  return (
    <section className="card flex shrink-0 flex-col items-start gap-2 px-5 py-4">
      <h3 className="text-strong font-semibold">{t('settings.access.title')}</h3>
      <p role="status" className="font-medium">
        {t(`settings.access.${access}`)}
      </p>
      <p className="text-secondary">{t('settings.access.why')}</p>
      {access !== 'granted' && (
        <>
          <p className="text-secondary">{t('settings.access.how')}</p>
          <Button
            onPress={() =>
              openSystemPage('fullDiskAccess').then(
                () => setProblem(false),
                () => setProblem(true),
              )
            }
          >
            {t('settings.access.open')}
          </Button>
          {isProblem && (
            <p role="alert" className="text-danger">
              {t('settings.access.notOpened')}
            </p>
          )}
        </>
      )}
    </section>
  );
}
