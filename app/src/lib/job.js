/** @file Runs a scan of the engine and hands out its messages in bundles. */
import { cancelJob, EngineProblem, startJob } from './ipc.js';

/** Hundreds of small messages arrive within seconds. They are shown together, this often. */
const SHOW_EVERY_MS = 100;

/** @typedef {import('./schemas.js').JobEvent} JobEvent */
/** @typedef {{ stop: () => void, leave: () => void }} Scan */

/**
 * Starts one scan.
 *
 * @param {import('./schemas.js').FeatureId} feature The feature that is scanned.
 * @param {(events: JobEvent[]) => void} show Gets the messages in bundles.
 * @returns {Scan} `stop` ends the scan and still shows what it says last. `leave` ends it and shows
 *   nothing more.
 */
export function scan(feature, show) {
  /** @type {JobEvent[]} */
  let waiting = [];
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  let isLeft = false;

  /** @param {JobEvent} event A message. */
  const receive = (event) => {
    if (isLeft) return;
    waiting.push(event);
    timer ??= setTimeout(() => {
      timer = undefined;
      const events = waiting;
      waiting = [];
      show(events);
    }, SHOW_EVERY_MS);
  };
  const job = startJob(feature, receive);
  job.catch((problem) => {
    const code = problem instanceof EngineProblem ? problem.code : 'INTERNAL';
    receive({ type: 'failed', error: { code, detail: '' } });
  });
  // If it cannot be stopped, it has ended already.
  const stop = () => void job.then(cancelJob).catch(() => {});
  return {
    stop,
    leave: () => {
      isLeft = true;
      clearTimeout(timer);
      stop();
    },
  };
}
