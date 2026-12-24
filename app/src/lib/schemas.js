/**
 * @file The form of everything that comes from the engine. The examples in `tests/ipc/` are read by
 * the tests of both sides.
 */
import * as v from 'valibot';

export const platformSchema = v.picklist(['windows', 'macos', 'linux']);

export const featureIdSchema = v.picklist([
  'apps',
  'leftovers',
  'cleanup',
  'startup',
  'extensions',
  'updates',
  'history',
]);

export const appInfoSchema = v.object({
  version: v.string(),
  platform: platformSchema,
  features: v.array(
    v.object({ id: featureIdSchema, stage: v.picklist(['stable', 'preview', 'off']) }),
  ),
});

export const settingsSchema = v.object({ theme: v.picklist(['system', 'light', 'dark']) });

export const errorSchema = v.object({
  code: v.picklist([
    'FEATURE_UNAVAILABLE',
    'JOB_NOT_FOUND',
    'SETTINGS_UNREADABLE',
    'SETTINGS_NOT_SAVED',
    'INTERNAL',
  ]),
  itemId: v.optional(v.string()),
  detail: v.string(),
});

export const jobEventSchema = v.variant('type', [
  v.object({ type: v.literal('progress'), checked: v.number() }),
  v.object({ type: v.literal('partial'), rows: v.array(v.unknown()) }),
  v.object({ type: v.literal('done'), outcome: v.picklist(['finished', 'cancelled']) }),
  v.object({ type: v.literal('failed'), error: errorSchema }),
]);

/** @typedef {v.InferOutput<typeof platformSchema>} Platform */
/** @typedef {v.InferOutput<typeof featureIdSchema>} FeatureId */
/** @typedef {v.InferOutput<typeof appInfoSchema>} AppInfo */
/** @typedef {v.InferOutput<typeof settingsSchema>} Settings */
/** @typedef {v.InferOutput<typeof errorSchema>} EngineError */
/** @typedef {v.InferOutput<typeof jobEventSchema>} JobEvent */
