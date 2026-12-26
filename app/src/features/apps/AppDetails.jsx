/** @file The right side of the list, with everything about the selected app. */
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppTile } from '../../components/AppTile.jsx';
import { Button } from '../../components/Button.jsx';
import { Facts, HeadCard } from '../../components/Facts.jsx';
import { formatDay, formatSize } from '../../lib/format.js';
import { usePlatform } from '../../lib/platform.js';

/** @typedef {import('../../lib/schemas.js').AppDetails} Details */

/**
 * Shows one app. Give it the id as `key`, so that it starts new for each app.
 *
 * @param {object} props What to show and do.
 * @param {import('./app-list.js').AppItem} props.app The app.
 * @param {(appId: string) => Promise<Details>} props.loadDetails Asks the engine for more.
 * @param {(appId: string) => Promise<unknown>} props.onOpenFolder Shows its folder.
 * @returns {import('react').ReactElement} The facts.
 */
export function AppDetails({ app, loadDetails, onOpenFolder }) {
  const { t } = useTranslation();
  const platform = usePlatform();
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

  const unknown = t('apps.unknown');
  // What was asked for and did not come is unknown, and not still on its way.
  const pending = problem ? unknown : t('apps.pending');
  const { signature } = details ?? {};
  return (
    <section aria-label={app.name} className="flex flex-col gap-6">
      <HeadCard
        tile={<AppTile name={app.name} icon={app.icon} isLarge />}
        name={app.name}
        aside={app.size ? formatSize(app.size, platform) : t('size.pending')}
      >
        <Facts
          isPlain
          facts={[
            [t('apps.facts.developer'), app.publisher ?? unknown],
            [
              t('apps.facts.verification'),
              signature
                ? t(`apps.signatures.${signature.kind}`, {
                    by: signature.kind === 'signed' ? signature.by : '',
                  })
                : pending,
            ],
            [t('apps.facts.status'), details ? t(`apps.states.${details.state}`) : pending],
          ]}
        />
      </HeadCard>
      {problem && (
        <p role="alert" className="text-danger">
          {t(`problem.${problem}`)}
        </p>
      )}
      <div className="flex flex-col gap-3">
        <h3 className="text-title font-bold">{t('apps.general')}</h3>
        <Facts
          facts={[
            [t('apps.facts.version'), app.version ?? unknown],
            [t('apps.facts.identifier'), details ? (details.identifier ?? unknown) : pending],
            [t('apps.facts.scope'), t(`apps.scopes.${app.scope}`)],
            [
              t('apps.facts.location'),
              details?.location ? (
                <span className="flex flex-col items-end gap-2">
                  {details.location}
                  {!details.isLocationRecorded && (
                    <span className="text-small text-secondary font-normal">
                      {t('apps.workedOut')}
                    </span>
                  )}
                  <Button onPress={openFolder}>{t('apps.openFolder')}</Button>
                </span>
              ) : details ? (
                unknown
              ) : (
                pending
              ),
            ],
            [t('apps.facts.installed'), formatDay(app.installed)],
            [t('apps.facts.source'), details ? t(`apps.sources.${details.source}`) : pending],
          ]}
        />
      </div>
    </section>
  );
}
