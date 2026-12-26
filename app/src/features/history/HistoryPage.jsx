/** @file Connects the history with the engine. */
import { CircleAlert } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';
import { Notice } from '../../components/Notice.jsx';
import { Panes } from '../../components/Panes.jsx';
import { getHistory, purgeItems, putBackItems } from '../../lib/ipc.js';
import { HistoryScreen } from './HistoryScreen.jsx';

/** @typedef {import('../../lib/schemas.js').ErrorCode} ErrorCode */

/**
 * Loads the history, and loads it again after every change.
 *
 * @param {{ onChange: () => void }} props Told when something came back, because the list of apps
 *   may be different then.
 * @returns {import('react').ReactElement} The screen, without a list for a moment.
 */
export function HistoryPage({ onChange }) {
  const { t } = useTranslation();
  const [history, setHistory] = useState(
    /** @type {import('../../lib/schemas.js').History | null} */ (null),
  );
  const [problem, setProblem] = useState(/** @type {ErrorCode | null} */ (null));
  const [reasons, setReasons] = useState(/** @type {Record<string, string>} */ ({}));
  const [isBusy, setBusy] = useState(false);

  const load = useCallback(
    () =>
      getHistory().then(setHistory, (/** @type {any} */ error) =>
        setProblem(error.code ?? 'INTERNAL'),
      ),
    [],
  );
  useEffect(() => void load(), [load]);

  /**
   * Asks the engine to change items, and shows what it did.
   *
   * @param {typeof putBackItems} action What to do.
   * @param {string} entryId The removal.
   * @param {string[]} itemIds The items.
   * @returns {Promise<void>} Ends when the new history is there.
   */
  const act = async (action, entryId, itemIds) => {
    setBusy(true);
    setProblem(null);
    try {
      const results = await action(entryId, itemIds);
      setReasons(Object.fromEntries(results.flatMap(({ id, left }) => (left ? [[id, left]] : []))));
      if (action === putBackItems) onChange();
    } catch (/** @type {any} */ error) {
      setProblem(error.code ?? 'INTERNAL');
    }
    await load();
    setBusy(false);
  };

  if (!history) {
    return (
      <Panes
        title={t('nav.history')}
        detail={
          problem && (
            <Notice
              icon={CircleAlert}
              title={t('history.failed')}
              action={<Button onPress={load}>{t('broken.again')}</Button>}
            >
              <p role="alert">{t(`problem.${problem}`)}</p>
            </Notice>
          )
        }
      >
        {null}
      </Panes>
    );
  }
  return (
    <HistoryScreen
      entries={history.entries}
      unreadable={history.unreadable}
      reasons={reasons}
      problem={problem}
      isBusy={isBusy}
      onPutBack={(entryId, itemIds) => act(putBackItems, entryId, itemIds)}
      onPurge={(entryId, itemIds) => act(purgeItems, entryId, itemIds)}
    />
  );
}
