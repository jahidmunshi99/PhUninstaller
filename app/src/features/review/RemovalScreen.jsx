/** @file A whole removal: the review, the work, and the result. */
import { CircleAlert, FolderSearch, LoaderCircle } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { usePlatform } from '../../lib/platform.js';
import { ResultScreen } from './ResultScreen.jsx';
import { ReviewScreen } from './ReviewScreen.jsx';
import { usePlan } from './usePlan.js';
import { useRemoval } from './useRemoval.js';

/** After these the user can decide to go on without the app's own uninstaller. */
const WITHOUT_IT = ['STILL_INSTALLED', 'UNINSTALLER_FAILED'];

/**
 * What is removed: an app of the list, or a plan of items that the user chose in a scan.
 *
 * @typedef {object} Subject
 * @property {import('../../lib/schemas.js').About} about What it is about.
 * @property {string} name The app, or what stands for several.
 * @property {string} [appId] The app, if it is one of the list.
 * @property {string | undefined} [icon] Its icon.
 * @property {import('../../lib/schemas.js').Plan} [plan] The plan, if it is there already.
 */

/**
 * Leads through one removal. Nothing happens before the button in the review.
 *
 * @param {object} props What to remove and do.
 * @param {Subject} props.subject What is removed.
 * @param {(isWorking: boolean) => void} props.onWorking Told when work starts and ends. Must stay
 *   the same function.
 * @param {() => void} props.onHistory Opens the history.
 * @param {() => void} props.onClose The way back to the list.
 * @returns {import('react').ReactElement} The screen.
 */
export function RemovalScreen({ subject, onWorking, onHistory, onClose }) {
  const { t } = useTranslation();
  const platform = usePlatform();
  const removal = useRemoval(onWorking);
  const [review, setReview] = useState(
    /** @type {{ round: number, given: import('../../lib/schemas.js').Plan | null, skips: boolean }} */ ({
      round: 0,
      given: subject.plan ?? null,
      skips: false,
    }),
  );
  /**
   * Starts a new review.
   *
   * @param {{ given?: import('../../lib/schemas.js').Plan | null, skips?: boolean }} next A plan
   *   that is there already, and if the app's own uninstaller is left out.
   * @returns {void}
   */
  const reviewAgain = ({ given = null, skips = false }) => {
    setReview({ round: review.round + 1, given, skips });
    removal.reset();
  };

  const { about, name } = subject;
  /**
   * A text that can be different for a scan.
   *
   * @param {string} key Its key.
   * @returns {string[]} The special one, and the general one.
   */
  const own = (key) => [`about.${about}.${key}`, key];
  const { phase, step, items, next, problem } = removal.state;
  if (phase === 'working') {
    return (
      <Notice
        key="working"
        isScreen
        icon={LoaderCircle}
        title={t(own(`working.${step ?? 'start'}`), { name, context: platform })}
        action={
          step !== 'admin' && (
            <Button onPress={removal.stop}>
              {t(step === 'uninstaller' ? 'working.stopWaiting' : 'working.stop')}
            </Button>
          )
        }
      >
        <p role="status">{t(`working.${step ?? 'start'}Text`, { context: platform })}</p>
      </Notice>
    );
  }
  if (phase === 'failed' && problem) {
    return (
      <Notice
        key="failed"
        isScreen
        icon={CircleAlert}
        title={t(own('working.failed'), { name })}
        action={
          <div className="flex flex-wrap gap-3">
            {/* A plan works once. The engine makes a new one only for an app. */}
            {subject.appId && (
              <Button look="primary" onPress={() => reviewAgain({ skips: review.skips })}>
                {t('working.reviewAgain')}
              </Button>
            )}
            {WITHOUT_IT.includes(problem) && (
              <Button onPress={() => reviewAgain({ skips: true })}>{t('working.without')}</Button>
            )}
            <Button onPress={onClose}>{t(own('review.back'))}</Button>
          </div>
        }
      >
        <p role="alert">{t(`problem.${problem}`)}</p>
      </Notice>
    );
  }
  if (phase === 'done') {
    return (
      <ResultScreen
        about={about}
        appName={name}
        items={items}
        next={next}
        onNext={() => reviewAgain({ given: next })}
        onHistory={onHistory}
        onClose={onClose}
      />
    );
  }
  return (
    <Review
      key={review.round}
      subject={subject}
      given={review.given}
      skipsUninstaller={review.skips}
      onCancel={onClose}
      onConfirm={(planId, itemIds) => removal.start(planId, itemIds, review.skips)}
    />
  );
}

/**
 * Finds the plan and shows it.
 *
 * @param {object} props What to show and do.
 * @param {Subject} props.subject What is removed.
 * @param {import('../../lib/schemas.js').Plan | null} props.given A plan that is there already.
 * @param {boolean} props.skipsUninstaller If the app's own uninstaller is left out.
 * @param {() => void} props.onCancel The way back.
 * @param {(planId: string, itemIds: string[]) => void} props.onConfirm Starts the removal.
 * @returns {import('react').ReactElement} The review.
 */
function Review({ subject, given, skipsUninstaller, onCancel, onConfirm }) {
  const { t } = useTranslation();
  const { plan, problem, retry } = usePlan(subject.appId ?? '', given);

  if (plan) {
    return (
      <ReviewScreen
        plan={plan}
        icon={subject.icon}
        skipsUninstaller={skipsUninstaller}
        onCancel={onCancel}
        onConfirm={(itemIds) => onConfirm(plan.id, itemIds)}
      />
    );
  }
  const back = <Button onPress={onCancel}>{t('review.back')}</Button>;
  return problem ? (
    <Notice
      key="failed"
      isScreen
      icon={CircleAlert}
      title={t('review.failed', { name: subject.name })}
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
    <Notice
      key="searching"
      isScreen
      icon={FolderSearch}
      title={t('review.searching', { name: subject.name })}
      action={back}
    >
      <p role="status">{t('review.searchingText')}</p>
    </Notice>
  );
}
