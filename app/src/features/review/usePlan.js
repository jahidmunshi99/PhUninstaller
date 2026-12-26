/** @file Asks the engine for the plan of one app, and then for the sizes of its items. */
import * as v from 'valibot';
import { useCallback, useEffect, useState } from 'react';
import { cancelJob, createPlan, measurePlan } from '../../lib/ipc.js';
import { bundle } from '../../lib/job.js';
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
  const [plan, setPlan] = useState(
    /** @type {import('./ReviewScreen.jsx').PlanView | null} */ (given && withoutSizes(given)),
  );
  const [problem, setProblem] = useState(
    /** @type {import('../../lib/schemas.js').ErrorCode | null} */ (null),
  );
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let isLeft = false;
    /** @type {Promise<string> | undefined} */
    let job;
    const messages = bundle((events) => setPlan((before) => before && addSizes(before, events)));
    const answer = given ? Promise.resolve(given) : createPlan(appId);
    answer.then(
      (answer) => {
        if (isLeft) return;
        setPlan(withoutSizes(answer));
        job = measurePlan(answer.id, messages.receive);
        job.catch(() => messages.receive({ type: 'done', outcome: 'cancelled' }));
      },
      (error) => !isLeft && setProblem(error.code ?? 'INTERNAL'),
    );
    return () => {
      isLeft = true;
      messages.leave();
      // If it cannot be stopped, it has ended already.
      job?.then(cancelJob).catch(() => {});
    };
  }, [appId, given, attempt]);

  const retry = useCallback(() => {
    setProblem(null);
    setAttempt((before) => before + 1);
  }, []);

  return { plan, problem, retry };
}

/**
 * A plan before anything was measured.
 *
 * @param {Plan} plan The plan of the engine.
 * @returns {import('./ReviewScreen.jsx').PlanView} The plan for the screen.
 */
function withoutSizes(plan) {
  return {
    ...plan,
    items: plan.items.map((item) => ({
      ...item,
      // A key takes no space worth counting, and the list does not show a size for it.
      size: item.kind === 'registry' ? { kind: 'known', bytes: 0 } : null,
    })),
  };
}

/**
 * Takes in what was measured. An item without news stays the same object, so that its row is not
 * drawn again.
 *
 * @param {import('./ReviewScreen.jsx').PlanView} plan The plan so far.
 * @param {import('../../lib/schemas.js').JobEvent[]} events The messages.
 * @returns {import('./ReviewScreen.jsx').PlanView} The plan with the new sizes.
 */
export function addSizes(plan, events) {
  /** @type {Map<string, Size>} */
  const sizes = new Map();
  let isMeasured = false;
  for (const event of events) {
    if (event.type === 'partial') {
      const rows = v.safeParse(v.array(itemSizeSchema), event.rows);
      // A size in the wrong form stays unknown.
      if (rows.success) for (const { id, size } of rows.output) sizes.set(id, size);
    }
    if (event.type === 'done' || event.type === 'failed') isMeasured = true;
  }
  return {
    ...plan,
    items: plan.items.map((item) => {
      const size =
        sizes.get(item.id) ??
        item.size ??
        (isMeasured ? { kind: /** @type {const} */ ('unknown') } : null);
      return size === item.size ? item : { ...item, size };
    }),
  };
}
