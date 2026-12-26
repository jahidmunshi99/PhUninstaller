/** @file Checks the schemas against the examples that the engine's tests use too. */
import * as v from 'valibot';
import { expect, test } from 'vitest';
import appDetails from '../../../tests/ipc/app-details.json';
import appInfo from '../../../tests/ipc/app-info.json';
import appRows from '../../../tests/ipc/app-rows.json';
import error from '../../../tests/ipc/error.json';
import jobEvents from '../../../tests/ipc/job-events.json';
import foundRows from '../../../tests/ipc/found-rows.json';
import ownUpdate from '../../../tests/ipc/own-update.json';
import updateRows from '../../../tests/ipc/update-rows.json';
import startupRows from '../../../tests/ipc/startup-rows.json';
import history from '../../../tests/ipc/history.json';
import plan from '../../../tests/ipc/plan.json';
import removalRows from '../../../tests/ipc/removal-rows.json';
import settings from '../../../tests/ipc/settings.json';
import {
  appDetailsSchema,
  appRowSchema,
  appInfoSchema,
  errorSchema,
  foundRowSchema,
  ownUpdateSchema,
  startupRowSchema,
  updateRowSchema,
  historySchema,
  jobEventSchema,
  planSchema,
  removalRowSchema,
  settingsSchema,
} from './schemas.js';

test('the examples of the engine are accepted unchanged', () => {
  expect(v.parse(appInfoSchema, appInfo)).toEqual(appInfo);
  expect(v.parse(appDetailsSchema, appDetails)).toEqual(appDetails);
  expect(v.parse(v.array(appRowSchema), appRows)).toEqual(appRows);
  expect(v.parse(errorSchema, error)).toEqual(error);
  expect(v.parse(v.array(jobEventSchema), jobEvents)).toEqual(jobEvents);
  expect(v.parse(planSchema, plan)).toEqual(plan);
  expect(v.parse(v.array(removalRowSchema), removalRows)).toEqual(removalRows);
  expect(v.parse(v.array(foundRowSchema), foundRows)).toEqual(foundRows);
  expect(v.parse(v.array(updateRowSchema), updateRows)).toEqual(updateRows);
  expect(v.parse(ownUpdateSchema, ownUpdate)).toEqual(ownUpdate);
  expect(v.parse(v.array(startupRowSchema), startupRows)).toEqual(startupRows);
  expect(v.parse(historySchema, history)).toEqual(history);
  expect(v.parse(settingsSchema, settings)).toEqual(settings);
});
