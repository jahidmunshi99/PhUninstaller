/** @file Asks the engine for the plan of one app, and then for the sizes of its items. */
import * as v from 'valibot';
import { useCallback, useEffect, useState } from 'react';
import { cancelJob, createPlan, measurePlan } from '../../lib/ipc.js';
import { itemSizeSchema } from '../../lib/schemas.js';

/** @typedef {import('../../lib/schemas.js').Plan} Plan */
/** @typedef {import('../../lib/format.js').Size} Size */

/**
 * Loads a plan. Nothing is removed by it.
 *
 * @param {string} appId The app.
 * @param {Plan | null} [given] A plan that the engine made already.
 * @returns {{ plan: import('./ReviewScreen.jsx').PlanView | null, problem: import('../../lib/schemas.js').ErrorCode | null, retry: () => void }}
 *   The plan as soon as it is there, why there is none, and a way to try again.
 */
export function usePlan(appId, given = null) {
  const [plan, setPlan] = useState(/** @type {Plan | null} */ (null));
  const [sizes, setSizes] = useState(/** @type {Record<string, Size>} */ ({}));
  const [isMeasured, setMeasured] = useState(false);
  const [problem, setProblem] = useState(
    /** @type {import('../../lib/schemas.js').ErrorCode | null} */ (null),
  );
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let isLeft = false;
    /** @type {Promise<string> | undefined} */
    let job;
    const answer = given ? Promise.resolve(given) : createPlan(appId);
    answer.then(
      (answer) => {
        if (isLeft) return;
        setPlan(answer);
        job = measurePlan(answer.id, (event) => {
          if (isLeft) return;
          if (event.type === 'partial') {
            const rows = v.safeParse(v.array(itemSizeSchema), event.rows);
            // A size in the wrong form stays unknown.
            if (rows.success) {
              const more = Object.fromEntries(rows.output.map(({ id, size }) => [id, size]));
              setSizes((before) => ({ ...before, ...more }));
            }
          }
          if (event.type === 'done' || event.type === 'failed') setMeasured(true);
        });
        job.catch(() => !isLeft && setMeasured(true));
      },
      (error) => !isLeft && setProblem(error.code ?? 'INTERNAL'),
    );
    return () => {
      isLeft = true;
      // If it cannot be stopped, it has ended already.
      job?.then(cancelJob).catch(() => {});
    };
  }, [appId, given, attempt]);

  const retry = useCallback(() => {
    setProblem(null);
    setAttempt((before) => before + 1);
  }, []);

  const view = plan && {
    ...plan,
    items: plan.items.map((item) => ({ ...item, size: sizeOf(item, sizes, isMeasured) })),
  };
  return { plan: view, problem, retry };
}

/**
 * The size of an item, or null while it is not known yet.
 *
 * @param {Plan['items'][number]} item The item.
 * @param {Record<string, Size>} sizes What was measured.
 * @param {boolean} isMeasured If nothing more will come.
 * @returns {Size | null} The size.
 */
function sizeOf(item, sizes, isMeasured) {
  // A key takes no space worth counting, and the list does not show a size for it.
  if (item.kind === 'registry') return { kind: 'known', bytes: 0 };
  return sizes[item.id] ?? (isMeasured ? { kind: 'unknown' } : null);
}
