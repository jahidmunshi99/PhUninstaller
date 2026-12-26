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
  historySchema,
  jobIdSchema,
  planSchema,
  returnedSchema,
  ownUpdateSchema,
  settingsSchema,
  switchedSchema,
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
  return call('job_start', jobIdSchema, { feature, events: channel(onEvent) });
}

/**
 * The way for the messages of one job.
 *
 * @param {(event: import('./schemas.js').JobEvent) => void} onEvent Gets every message.
 * @returns {Channel<unknown>} The channel.
 */
function channel(onEvent) {
  return new Channel((message) => {
    const event = v.safeParse(jobEventSchema, message);
    onEvent(
      event.success
        ? event.output
        : { type: 'failed', error: { code: 'INTERNAL', detail: 'a message had the wrong form' } },
    );
  });
}

/**
 * Finds everything that belongs to an app. It removes nothing.
 *
 * @param {string} appId The app.
 * @returns {Promise<import('./schemas.js').Plan>} The plan.
 */
export const createPlan = (appId) => call('plan_create', planSchema, { appId });

/**
 * Makes a plan of the items that the user chose in the newest scan. It removes nothing.
 *
 * @param {'leftovers' | 'cleanup' | 'extensions'} feature The scan.
 * @param {string[]} itemIds The items.
 * @returns {Promise<import('./schemas.js').Plan>} The plan.
 */
export const choosePlan = (feature, itemIds) =>
  call('plan_choose', planSchema, { feature, itemIds });

/**
 * Starts measuring the items of a plan.
 *
 * @param {string} planId The plan.
 * @param {(event: import('./schemas.js').JobEvent) => void} onEvent Gets every message.
 * @returns {Promise<string>} The id of the job.
 */
export const measurePlan = (planId, onEvent) =>
  call('plan_measure', jobIdSchema, { planId, events: channel(onEvent) });

/**
 * Carries out a plan that the user agreed to. Only ids are sent.
 *
 * @param {string} planId The plan.
 * @param {string[]} itemIds The items that the user chose.
 * @param {boolean} skipUninstaller If the app's own uninstaller is left out.
 * @param {(event: import('./schemas.js').JobEvent) => void} onEvent Gets every message.
 * @returns {Promise<string>} The id of the job.
 */
export const executePlan = (planId, itemIds, skipUninstaller, onEvent) =>
  call('plan_execute', jobIdSchema, {
    planId,
    itemIds,
    skipUninstaller,
    events: channel(onEvent),
  });

/**
 * Asks for everything that was removed.
 *
 * @returns {Promise<import('./schemas.js').History>} The removals, the newest first.
 */
export const getHistory = () => call('history_list', historySchema);

/**
 * Puts items back where they were.
 *
 * @param {string} entryId The removal.
 * @param {string[]} itemIds The items.
 * @returns {Promise<import('./schemas.js').ReturnedItems>} What happened to each one.
 */
export const putBackItems = (entryId, itemIds) =>
  call('history_restore', returnedSchema, { entryId, itemIds });

/**
 * Deletes items of the quarantine for good. Ask the user first.
 *
 * @param {string} entryId The removal.
 * @param {string[]} itemIds The items.
 * @returns {Promise<import('./schemas.js').ReturnedItems>} What happened to each one.
 */
export const purgeItems = (entryId, itemIds) =>
  call('quarantine_purge', returnedSchema, { entryId, itemIds });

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
 * Switches something that starts by itself.
 *
 * @param {string} itemId The item of the newest list.
 * @param {boolean} isOn If it starts from now on.
 * @returns {Promise<import('./schemas.js').Switched>} What the system says after that.
 */
export const setStartup = (itemId, isOn) => call('startup_set', switchedSchema, { itemId, isOn });

/**
 * Asks which permissions PhUninstaller has.
 *
 * @returns {Promise<import('./schemas.js').SystemAccess>} The answer.
 */
export const getSystemAccess = () => call('system_access', systemAccessSchema);

/**
 * Opens a page of the system's settings.
 *
 * @param {'fullDiskAccess' | 'startup'} page The page.
 * @returns {Promise<null>} Nothing. Fails if it did not open.
 */
export const openSystemPage = (page) => call('system_open', v.null(), { page });

/**
 * Opens the page of an app in the browser.
 *
 * @param {string} appId An app from the newest check for updates.
 * @returns {Promise<null>} Nothing. Fails if it did not open.
 */
export const openUpdatePage = (appId) => call('update_open', v.null(), { appId });

/**
 * Asks GitHub for the newest version of PhUninstaller.
 *
 * @returns {Promise<import('./schemas.js').OwnUpdate>} The version. Fails without an answer.
 */
export const getOwnUpdate = () => call('own_update', ownUpdateSchema);

/**
 * Loads and installs the newest PhUninstaller. The app then starts again by itself.
 *
 * @param {(event: import('./schemas.js').JobEvent) => void} onEvent Gets every message. `progress`
 *   counts percent.
 * @returns {Promise<string>} The id of the job.
 */
export const installOwnUpdate = (onEvent) =>
  call('own_update_install', jobIdSchema, { events: channel(onEvent) });

/**
 * Opens the page with the releases of PhUninstaller.
 *
 * @returns {Promise<null>} Nothing. Fails if it did not open.
 */
export const openOwnPage = () => call('own_update_open', v.null());
