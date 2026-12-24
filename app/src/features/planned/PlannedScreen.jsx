/** @file Stands where a feature will be until it is built. */
import { useTranslation } from 'react-i18next';
import { Notice } from '../../components/Notice.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';

/**
 * Says what the screen will do and when it comes.
 *
 * @param {{ feature: import('../index.js').FeatureEntry }} props The feature.
 * @returns {import('react').ReactElement} The screen.
 */
export function PlannedScreen({ feature }) {
  const { t } = useTranslation();
  return (
    <>
      <ScreenHeader title={t(`nav.${feature.id}`)} />
      <Notice icon={feature.icon} title={t('planned.title')}>
        <p>{t(`planned.${feature.id}`)}</p>
        <p>{t('planned.phase', { phase: feature.phase })}</p>
      </Notice>
    </>
  );
}
