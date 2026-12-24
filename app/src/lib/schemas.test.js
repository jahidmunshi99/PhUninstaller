/** @file Checks the schemas against the examples that the engine's tests use too. */
import * as v from 'valibot';
import { expect, test } from 'vitest';
import appDetails from '../../../tests/ipc/app-details.json';
import appInfo from '../../../tests/ipc/app-info.json';
import appRows from '../../../tests/ipc/app-rows.json';
import error from '../../../tests/ipc/error.json';
import jobEvents from '../../../tests/ipc/job-events.json';
import plan from '../../../tests/ipc/plan.json';
import settings from '../../../tests/ipc/settings.json';
import {
  appDetailsSchema,
  appRowSchema,
  appInfoSchema,
  errorSchema,
  jobEventSchema,
  planSchema,
  settingsSchema,
} from './schemas.js';

test('the examples of the engine are accepted unchanged', () => {
  expect(v.parse(appInfoSchema, appInfo)).toEqual(appInfo);
  expect(v.parse(appDetailsSchema, appDetails)).toEqual(appDetails);
  expect(v.parse(v.array(appRowSchema), appRows)).toEqual(appRows);
  expect(v.parse(errorSchema, error)).toEqual(error);
  expect(v.parse(v.array(jobEventSchema), jobEvents)).toEqual(jobEvents);
  expect(v.parse(planSchema, plan)).toEqual(plan);
  expect(v.parse(settingsSchema, settings)).toEqual(settings);
});
