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

export const settingsSchema = v.object({
  theme: v.picklist(['system', 'light', 'dark']),
  isExpert: v.boolean(),
  checksForUpdates: v.boolean(),
});

export const errorSchema = v.object({
  code: v.picklist([
    'FEATURE_UNAVAILABLE',
    'JOB_NOT_FOUND',
    'APPS_UNREADABLE',
    'APP_NOT_FOUND',
    'OPEN_FAILED',
    'PLACES_UNKNOWN',
    'PLAN_NOT_FOUND',
    'PLAN_EXPIRED',
    'ITEM_NOT_FOUND',
    'ONLY_ONE',
    'APP_RUNNING',
    'UNINSTALLER_FAILED',
    'STILL_INSTALLED',
    'BUSY',
    'JOURNAL_FAILED',
    'REMOVAL_NOT_FOUND',
    'UPDATE_CHECK_FAILED',
    'UPDATE_FAILED',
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

export const jobIdSchema = v.string();

export const sizeSchema = v.variant('kind', [
  v.object({ kind: v.literal('known'), bytes: v.number() }),
  v.object({ kind: v.literal('partial'), bytes: v.number() }),
  v.object({ kind: v.literal('unknown') }),
]);

const appPlaceSchema = v.picklist([
  'registryAllUsers',
  'registryAllUsers32',
  'registryCurrentUser',
  'storePackages',
  'applications',
  'userApplications',
]);

export const appRowSchema = v.variant('type', [
  v.object({
    type: v.literal('app'),
    id: v.string(),
    name: v.string(),
    publisher: v.nullable(v.string()),
    version: v.nullable(v.string()),
    installed: v.nullable(v.string()),
    scope: v.picklist(['currentUser', 'allUsers']),
  }),
  v.object({
    type: v.literal('update'),
    id: v.string(),
    size: v.optional(sizeSchema),
    icon: v.optional(v.pipe(v.string(), v.startsWith('data:image/png;base64,'))),
    publisher: v.optional(v.string()),
    installed: v.optional(v.string()),
  }),
  v.object({
    type: v.literal('place'),
    place: appPlaceSchema,
    hidden: v.number(),
    unreadable: v.number(),
  }),
  v.object({ type: v.literal('placeFailed'), place: appPlaceSchema }),
]);

export const appDetailsSchema = v.object({
  id: v.string(),
  source: v.picklist([
    'windowsRegistry',
    'windowsMsi',
    'windowsRegistry32',
    'windowsMsi32',
    'windowsStore',
    'macBundle',
    'macAppStore',
  ]),
  identifier: v.nullable(v.string()),
  location: v.nullable(v.string()),
  isLocationRecorded: v.boolean(),
  signature: v.variant('kind', [
    v.object({ kind: v.literal('signed'), by: v.string() }),
    v.object({ kind: v.picklist(['notSigned', 'invalid', 'unknown']) }),
  ]),
  state: v.picklist(['running', 'notRunning', 'unknown']),
});

export const systemAccessSchema = v.object({
  fullDiskAccess: v.picklist(['notNeeded', 'granted', 'missing', 'unknown']),
});

const reasonSchema = v.variant('code', [
  v.object({
    code: v.picklist([
      'identifier',
      'partOfIdentifier',
      'inPublisherFolder',
      'publisher',
      'publisherPrefix',
      'programName',
      'missingProgram',
      'unusedIdentifier',
      'cleanup',
      'addOn',
    ]),
    value: v.string(),
  }),
  v.object({
    code: v.picklist([
      'bundle',
      'installFolder',
      'workedOutFolder',
      'startsApp',
      'sameName',
      'sameProgramName',
      'containsName',
      'shortName',
      'noOwner',
    ]),
  }),
]);

const itemSchema = v.object({
  id: v.string(),
  name: v.string(),
  place: v.string(),
  kind: v.picklist(['file', 'registry']),
  reason: reasonSchema,
  confidence: v.picklist(['exact', 'likely', 'weak']),
  sharedWith: v.array(v.string()),
  holdsData: v.boolean(),
  isTicked: v.boolean(),
  needsAdmin: v.boolean(),
});

const aboutSchema = v.picklist(['app', 'leftovers', 'cleanup', 'extensions']);

export const planSchema = v.object({
  id: v.string(),
  about: aboutSchema,
  appId: v.nullable(v.string()),
  appName: v.string(),
  uninstaller: v.nullable(
    v.variant('kind', [
      v.object({ kind: v.literal('command'), command: v.string(), needsAdmin: v.boolean() }),
      v.object({ kind: v.literal('missing'), command: v.string() }),
      v.object({ kind: v.literal('store') }),
    ]),
  ),
  items: v.array(itemSchema),
  isListComplete: v.boolean(),
  unreadable: v.array(v.string()),
  refused: v.number(),
});

const groupKindSchema = v.variant('code', [
  v.object({ code: v.literal('removed'), name: v.string(), date: v.string() }),
  v.object({ code: v.picklist(['brokenEntry', 'missingProgram', 'noApp']), name: v.string() }),
  v.object({ code: v.literal('unknown') }),
  v.object({
    code: v.literal('cleanup'),
    category: v.picklist([
      'appCaches',
      'logs',
      'crashReports',
      'temporaryFiles',
      'developer',
      'installers',
      'screenSavers',
      'settingsPanes',
      'plugIns',
    ]),
  }),
]);

/** What a scan for leftovers, cleanup or extensions sends. */
export const foundRowSchema = v.variant('type', [
  v.object({ type: v.literal('group'), kind: groupKindSchema, items: v.array(itemSchema) }),
  v.object({
    type: v.literal('summary'),
    openApps: v.array(v.string()),
    isCertain: v.boolean(),
    unreadable: v.array(v.string()),
  }),
  v.object({
    type: v.literal('browser'),
    browser: v.picklist(['chrome', 'edge', 'brave', 'firefox']),
    profile: v.string(),
    extensions: v.array(
      v.object({
        name: v.string(),
        version: v.nullable(v.string()),
        isOn: v.nullable(v.boolean()),
      }),
    ),
  }),
  v.object({ type: v.literal('bin'), size: sizeSchema }),
  v.object({ type: v.literal('size'), id: v.string(), size: sizeSchema }),
]);

/** Why an item was left alone. */
export const whySchema = v.picklist([
  'gone',
  'changed',
  'protected',
  'inUse',
  'denied',
  'tooLarge',
  'noBin',
  'otherDrive',
  'declined',
  'noHelper',
  'taken',
  'stopped',
  'failed',
]);

const startupStateSchema = v.picklist(['on', 'off', 'unknown']);

export const startupRowSchema = v.variant('type', [
  v.object({
    type: v.literal('item'),
    id: v.string(),
    name: v.string(),
    app: v.nullable(v.string()),
    command: v.nullable(v.string()),
    source: v.picklist(['registry', 'folder', 'store', 'agent', 'daemon']),
    scope: v.picklist(['currentUser', 'allUsers']),
    state: startupStateSchema,
    isAtStart: v.boolean(),
    isMissing: v.boolean(),
    needsAdmin: v.boolean(),
    fixed: v.nullable(v.picklist(['store', 'policy', 'noName', 'noState'])),
  }),
  v.object({ type: v.literal('summary'), unreadable: v.array(v.string()) }),
]);

const updateSourceSchema = v.picklist(['ownFeed', 'appStore', 'homebrew', 'winGet']);

export const updateRowSchema = v.variant('type', [
  v.object({
    type: v.literal('update'),
    id: v.string(),
    name: v.string(),
    installed: v.nullable(v.string()),
    newest: v.string(),
    source: updateSourceSchema,
    hasPage: v.boolean(),
  }),
  v.object({
    type: v.literal('summary'),
    current: v.array(v.object({ name: v.string(), version: v.nullable(v.string()) })),
    notChecked: v.array(v.string()),
    failed: v.array(updateSourceSchema),
  }),
]);

export const ownUpdateSchema = v.object({
  newest: v.nullable(v.string()),
  isNewer: v.boolean(),
});

export const switchedSchema = v.object({
  state: startupStateSchema,
  left: v.nullable(whySchema),
});

export const removalRowSchema = v.variant('type', [
  v.object({ type: v.literal('step'), step: v.picklist(['uninstaller', 'items', 'admin']) }),
  v.object({
    type: v.literal('item'),
    id: v.string(),
    name: v.string(),
    place: v.string(),
    size: sizeSchema,
    left: v.nullable(whySchema),
  }),
  v.object({ type: v.literal('next'), plan: planSchema }),
]);

export const historySchema = v.object({
  entries: v.array(
    v.object({
      id: v.string(),
      appName: v.string(),
      about: aboutSchema,
      date: v.string(),
      uninstallerRan: v.boolean(),
      wasInterrupted: v.boolean(),
      items: v.array(
        v.object({
          id: v.string(),
          name: v.string(),
          place: v.string(),
          size: sizeSchema,
          state: v.picklist(['moved', 'returned', 'gone']),
          isInQuarantine: v.boolean(),
        }),
      ),
    }),
  ),
  unreadable: v.number(),
});

export const returnedSchema = v.array(v.object({ id: v.string(), left: v.nullable(whySchema) }));

export const itemSizeSchema = v.object({ id: v.string(), size: sizeSchema });

/** @typedef {v.InferOutput<typeof platformSchema>} Platform */
/** @typedef {v.InferOutput<typeof featureIdSchema>} FeatureId */
/** @typedef {v.InferOutput<typeof appInfoSchema>} AppInfo */
/** @typedef {v.InferOutput<typeof settingsSchema>} Settings */
/** @typedef {v.InferOutput<typeof errorSchema>} EngineError */
/** @typedef {v.InferOutput<typeof jobEventSchema>} JobEvent */
/** @typedef {EngineError['code']} ErrorCode */
/** @typedef {v.InferOutput<typeof appPlaceSchema>} AppPlace */
/** @typedef {v.InferOutput<typeof appRowSchema>} AppRow */
/** @typedef {v.InferOutput<typeof appDetailsSchema>} AppDetails */
/** @typedef {v.InferOutput<typeof systemAccessSchema>} SystemAccess */
/** @typedef {v.InferOutput<typeof planSchema>} Plan */
/** @typedef {v.InferOutput<typeof aboutSchema>} About */
/** @typedef {{ kind: v.InferOutput<typeof groupKindSchema>, items: v.InferOutput<typeof itemSchema>[] }} FoundGroup */
/** @typedef {Omit<Extract<v.InferOutput<typeof foundRowSchema>, { type: 'browser' }>, 'type'>} BrowserProfile */
/** @typedef {Omit<Extract<v.InferOutput<typeof startupRowSchema>, { type: 'item' }>, 'type'>} StartupItem */
/** @typedef {v.InferOutput<typeof switchedSchema>} Switched */
/** @typedef {Omit<Extract<v.InferOutput<typeof updateRowSchema>, { type: 'update' }>, 'type'>} AppUpdate */
/** @typedef {Omit<Extract<v.InferOutput<typeof updateRowSchema>, { type: 'summary' }>, 'type'>} UpdateSummary */
/** @typedef {v.InferOutput<typeof ownUpdateSchema>} OwnUpdate */
/** @typedef {v.InferOutput<typeof whySchema>} Why */
/** @typedef {Omit<Extract<v.InferOutput<typeof removalRowSchema>, { type: 'item' }>, 'type'>} ItemResult */
/** @typedef {v.InferOutput<typeof historySchema>} History */
/** @typedef {v.InferOutput<typeof returnedSchema>} ReturnedItems */
