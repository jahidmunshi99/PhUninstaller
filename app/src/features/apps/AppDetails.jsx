/** @file The panel below the list, with everything about the selected app. */
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';

/** @typedef {import('../../lib/schemas.js').AppDetails} Details */

/**
 * Shows one app. Give it the id as `key`, so that it starts new for each app.
 *
 * @param {object} props What to show and do.
 * @param {import('./app-list.js').AppItem} props.app The app.
 * @param {(appId: string) => Promise<Details>} props.loadDetails Asks the engine for more.
 * @param {(appId: string) => Promise<unknown>} props.onOpenFolder Shows its folder.
 * @param {(app: import('./app-list.js').AppItem) => void} [props.onUninstall] Starts the removal.
 *   Missing until Phase 4, except in the designs.
 * @param {(app: import('./app-list.js').AppItem) => void} [props.onPreview] Shows what a removal
 *   would take.
 * @returns {import('react').ReactElement} The panel.
 */
export function AppDetails({ app, loadDetails, onOpenFolder, onUninstall, onPreview }) {
  const { t } = useTranslation();
  const [details, setDetails] = useState(/** @type {Details | null} */ (null));
  const [problem, setProblem] = useState(/** @type {string | null} */ (null));

  useEffect(() => {
    let isCurrent = true;
    loadDetails(app.id).then(
      (answer) => isCurrent && setDetails(answer),
      (error) => isCurrent && setProblem(error.code ?? 'INTERNAL'),
    );
    return () => {
      isCurrent = false;
    };
  }, [app.id, loadDetails]);

  const openFolder = () =>
    onOpenFolder(app.id).then(
      () => setProblem(null),
      (error) => setProblem(error.code ?? 'INTERNAL'),
    );

  const facts = details && {
    folder: details.location ?? t('apps.unknown'),
    signature:
      details.signature.kind === 'signed'
        ? details.signature.by
        : t(`apps.signatures.${details.signature.kind}`),
    source: t(`apps.sources.${details.source}`),
    identifier: details.identifier ?? t('apps.unknown'),
  };
  return (
    <section aria-label={app.name} className="flex flex-col gap-3">
      <div className="flex items-center gap-3">
        <AppTile name={app.name} icon={app.icon} />
        <div className="mr-auto min-w-0">
          <h2 className="truncate font-semibold">{app.name}</h2>
          <p className="text-small text-secondary">
            {t(app.scope === 'allUsers' ? 'apps.scopeAll' : 'apps.scopeUser')}
            {details?.state === 'running' && ` · ${t('apps.running')}`}
            {!onUninstall && ` · ${t('apps.uninstallLater')}`}
          </p>
        </div>
        <Button isDisabled={!details?.location} onPress={openFolder}>
          {t('apps.openFolder')}
        </Button>
        {onPreview && (
          <Button look="primary" onPress={() => onPreview(app)}>
            {t('apps.preview')}
          </Button>
        )}
        {onUninstall && (
          <Button look="primary" onPress={() => onUninstall(app)}>
            {t('apps.uninstall')}
          </Button>
        )}
      </div>
      {problem && (
        <p role="alert" className="text-danger">
          {t(`problem.${problem}`)}
        </p>
      )}
      {facts ? (
        <dl className="text-small grid grid-cols-2 gap-x-6 gap-y-2">
          {Object.entries(facts).map(([name, value]) => (
            <div key={name} className="min-w-0">
              <dt className="text-secondary">
                {t(`apps.facts.${name}`)}
                {name === 'folder' &&
                  details.location &&
                  !details.isLocationRecorded &&
                  ` ${t('apps.workedOut')}`}
              </dt>
              <dd className="truncate select-text" title={value}>
                {value}
              </dd>
            </div>
          ))}
        </dl>
      ) : (
        !problem && <p className="text-small text-secondary">{t('apps.loading')}</p>
      )}
    </section>
  );
}
