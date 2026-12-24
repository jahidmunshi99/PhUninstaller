/** @file Shows what a removal would take, before PhUninstaller can remove anything. */
import { CircleAlert, FolderSearch } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { ReviewScreen } from './ReviewScreen.jsx';
import { usePlan } from './usePlan.js';

/**
 * Loads the plan of an app and shows it without a button that removes.
 *
 * @param {{ app: import('../apps/app-list.js').AppItem, onClose: () => void }} props
 *   The app, and the way back to the list.
 * @returns {import('react').ReactElement} The screen.
 */
export function PreviewScreen({ app, onClose }) {
  const { t } = useTranslation();
  const { plan, problem, retry } = usePlan(app.id);

  if (plan) return <ReviewScreen plan={plan} icon={app.icon} onCancel={onClose} />;
  const back = <Button onPress={onClose}>{t('review.back')}</Button>;
  return problem ? (
    <Notice
      icon={CircleAlert}
      title={t('review.failed', { name: app.name })}
      action={
        <div className="flex gap-3">
          <Button look="primary" onPress={retry}>
            {t('broken.again')}
          </Button>
          {back}
        </div>
      }
    >
      <p role="alert">{t(`problem.${problem}`)}</p>
    </Notice>
  ) : (
    <Notice icon={FolderSearch} title={t('review.searching', { name: app.name })} action={back}>
      <p role="status">{t('review.searchingText')}</p>
    </Notice>
  );
}
