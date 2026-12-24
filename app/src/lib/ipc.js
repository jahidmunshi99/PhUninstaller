/**
 * @file The only place that talks to the engine. Every answer is checked, and every problem comes
 * out as an `EngineProblem` with a code.
 */
import { Channel, invoke } from '@tauri-apps/api/core';
import * as v from 'valibot';
import {
  appDetailsSchema,
  appInfoSchema,
  errorSchema,
  jobEventSchema,
  jobIdSchema,
  settingsSchema,
  systemAccessSchema,
} from './schemas.js';

/** A problem from the engine. Screens choose their text by the code. */
export class EngineProblem extends Error {
  /** @param {import('./schemas.js').EngineError} error What the engine said. */
  constructor(error) {
    super(error.detail);
    this.name = 'EngineProblem';
    this.code = error.code;
  }
}

/**
 * Calls a command and checks its answer.
 *
 * @template {v.GenericSchema} S
 * @param {string} command Name of the command.
 * @param {S} schema Form of the answer.
 * @param {Record<string, unknown>} [input] What the command needs.
 * @returns {Promise<v.InferOutput<S>>} The checked answer.
 */
async function call(command, schema, input) {
  try {
    return v.parse(schema, await invoke(command, input));
  } catch (problem) {
    const known = v.safeParse(errorSchema, problem);
    throw new EngineProblem(
      known.success ? known.output : { code: 'INTERNAL', detail: String(problem) },
    );
  }
}

/**
 * Asks for the version, the system and the features.
 *
 * @returns {Promise<import('./schemas.js').AppInfo>} The answer.
 */
export const getAppInfo = () => call('app_info', appInfoSchema);

/**
 * Reads the settings.
 *
 * @returns {Promise<import('./schemas.js').Settings>} The settings.
 */
export const getSettings = () => call('settings_get', settingsSchema);

/**
 * Saves the settings.
 *
 * @param {import('./schemas.js').Settings} settings The new settings.
 * @returns {Promise<import('./schemas.js').Settings>} The settings as the engine saved them.
 */
export const saveSettings = (settings) => call('settings_set', settingsSchema, { settings });

/**
 * Starts the scan of a feature.
 *
 * @param {import('./schemas.js').FeatureId} feature The feature.
 * @param {(event: import('./schemas.js').JobEvent) => void} onEvent Gets every message. The last
 *   one is always `done` or `failed`.
 * @returns {Promise<string>} The id of the job.
 */
export function startJob(feature, onEvent) {
  const events = new Channel((message) => {
    const event = v.safeParse(jobEventSchema, message);
    onEvent(
      event.success
        ? event.output
        : { type: 'failed', error: { code: 'INTERNAL', detail: 'a message had the wrong form' } },
    );
  });
  return call('job_start', jobIdSchema, { feature, events });
}

/**
 * Asks a job to stop.
 *
 * @param {string} jobId The job.
 * @returns {Promise<null>} Nothing. Fails if the job has ended.
 */
export const cancelJob = (jobId) => call('job_cancel', v.null(), { jobId });

/**
 * Asks for everything about one app.
 *
 * @param {string} appId The app.
 * @returns {Promise<import('./schemas.js').AppDetails>} The answer.
 */
export const getAppDetails = (appId) => call('apps_details', appDetailsSchema, { appId });

/**
 * Shows the folder of an app in the file manager.
 *
 * @param {string} appId The app.
 * @returns {Promise<null>} Nothing. Fails if the folder is gone.
 */
export const showAppFolder = (appId) => call('apps_show_folder', v.null(), { appId });

/**
 * Asks which permissions PhUninstaller has.
 *
 * @returns {Promise<import('./schemas.js').SystemAccess>} The answer.
 */
export const getSystemAccess = () => call('system_access', systemAccessSchema);

/**
 * Opens a page of the system's settings.
 *
 * @param {'fullDiskAccess'} page The page.
 * @returns {Promise<null>} Nothing. Fails if it did not open.
 */
export const openSystemPage = (page) => call('system_open', v.null(), { page });
