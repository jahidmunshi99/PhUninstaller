/** @file Runs a scan of the engine and hands out its messages in bundles. */
import { startTransition } from 'react';
import { cancelJob, EngineProblem, startJob } from './ipc.js';

/** Hundreds of small messages arrive within seconds. They are shown together, this often. */
const SHOW_EVERY_MS = 250;

/** @typedef {import('./schemas.js').JobEvent} JobEvent */
/** @typedef {{ stop: () => void, leave: () => void }} Scan */

/**
 * Collects messages and shows them together. Drawing them can be interrupted, so that a press or a
 * key does not wait until a long list is drawn.
 *
 * @param {(events: JobEvent[]) => void} show Gets the messages, oldest first.
 * @returns {{ receive: (event: JobEvent) => void, leave: () => void }} `receive` takes a message.
 *   After `leave` nothing more is shown.
 */
export function bundle(show) {
  /** @type {JobEvent[]} */
  let waiting = [];
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  let isLeft = false;
  return {
    receive: (event) => {
      if (isLeft) return;
      waiting.push(event);
      timer ??= setTimeout(() => {
        timer = undefined;
        const events = waiting;
        waiting = [];
        startTransition(() => show(events));
      }, SHOW_EVERY_MS);
    },
    leave: () => {
      isLeft = true;
      clearTimeout(timer);
    },
  };
}

/**
 * Starts one scan.
 *
 * @param {import('./schemas.js').FeatureId} feature The feature that is scanned.
 * @param {(events: JobEvent[]) => void} show Gets the messages in bundles.
 * @returns {Scan} `stop` ends the scan and still shows what it says last. `leave` ends it and shows
 *   nothing more.
 */
export function scan(feature, show) {
  const { receive, leave } = bundle(show);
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
      leave();
      stop();
    },
  };
}
