/**
 * @file The only place that talks to the engine. Every answer is checked, and every problem comes
 * out as an `EngineProblem` with a code.
 */
import { invoke } from '@tauri-apps/api/core';
import * as v from 'valibot';
import { appInfoSchema, errorSchema, settingsSchema } from './schemas.js';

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
