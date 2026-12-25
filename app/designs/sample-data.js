/** @file Made-up apps for the designs. No real product is meant. */

import { EMPTY_LIST } from '../src/features/apps/app-list.js';

const MB = 1024 ** 2;

/**
 * @param {number} megabytes Size.
 * @returns {import('../src/lib/format.js').Size} The size.
 */
const mb = (megabytes) => ({ kind: 'known', bytes: megabytes * MB });

/** @type {[name: string, publisher: string | null, version: string | null, size: number | null, installed: string | null, isRunning?: boolean][]} */
const APPS = [
  ['Harbor Notes', 'Lantern Works', '4.2.1', 210, '2026-03-14', true],
  ['Harbor Tasks', 'Lantern Works', '1.8.0', 96, '2026-04-02'],
  ['Copperline Studio', 'Copperline Audio', '12.0.3', 3480, '2025-11-20'],
  ['Fern Weather', 'Hana Okafor', '2.0', 41, '2026-08-09'],
  ['Granite Backup', 'Northfield Systems', '7.5.12', 318, '2025-06-30', true],
  ['Kettle Timer', null, '1.1', 9, null],
  ['Marble Chess', 'Two Rooks', '5.3.0', 742, '2026-01-17'],
  ['Orchard Sheets', 'Orchard Office', '26.4', 1290, '2026-09-28'],
  ['Paperboat Reader', 'Paperboat', '3.9.4', 187, '2026-05-11'],
  ['Quarry 3D', 'Slate & Sons', '2026.2', 5630, '2026-02-25'],
  ['Relay Messenger', 'Relay', '8.14.2', 402, '2026-10-06', true],
  ['Sable Terminal', null, '0.31.0', null, '2026-07-19'],
  ['Tide Player', 'Tidewater Media', '6.0.1', 133, '2025-12-08'],
];

/**
 * Everything the designs show for one system.
 *
 * @param {'windows' | 'macos'} platform The system.
 * @returns {{
 *   list: import('../src/features/apps/app-list.js').AppList,
 *   details: (appId: string) => Promise<import('../src/lib/schemas.js').AppDetails>,
 *   plan: (appName: string) => import('../src/features/review/ReviewScreen.jsx').PlanView,
 *   leftInPlace: Record<string, import('../src/lib/schemas.js').Why>,
 *   history: import('../src/features/history/HistoryScreen.jsx').HistoryEntry[],
 * }} The data.
 */
export function sampleData(platform) {
  const isWindows = platform === 'windows';
  return {
    list: {
      ...EMPTY_LIST,
      phase: 'ready',
      hidden: 8,
      apps: APPS.map(([name, publisher, version, size, installed], index) => ({
        id: `app-${index}`,
        name,
        publisher,
        version,
        size: size === null ? { kind: 'unknown' } : mb(size),
        installed,
        scope: index % 3 === 0 ? 'allUsers' : 'currentUser',
      })),
    },
    details: async (id) => {
      const [name = '', publisher, , , , isRunning] = APPS[Number(id.slice(4))] ?? [];
      return {
        id,
        source: isWindows ? 'windowsRegistry' : 'macBundle',
        identifier: isWindows ? name : `com.example.${name.toLowerCase().replaceAll(' ', '-')}`,
        location: isWindows ? `C:\\Program Files\\${name}` : `/Applications/${name}.app`,
        isLocationRecorded: true,
        signature: publisher ? { kind: 'signed', by: publisher } : { kind: 'notSigned' },
        state: isRunning ? 'running' : 'notRunning',
      };
    },
    plan: isWindows ? windowsPlan : macosPlan,
    leftInPlace: isWindows ? { logs: 'inUse' } : {},
    history: [
      {
        id: 'old-1',
        appName: 'Lumen Paint',
        date: '2026-12-18T09:12:00',
        uninstallerRan: isWindows,
        wasInterrupted: false,
        items: [
          {
            id: 'a',
            name: 'Lumen Paint',
            place: isWindows
              ? 'C:\\Users\\Sam\\AppData\\Roaming\\Lumen Paint'
              : '/Users/sam/Library/Application Support/Lumen Paint',
            size: mb(58),
            state: 'moved',
            isInQuarantine: false,
          },
          {
            id: 'b',
            name: isWindows ? 'Lumen Paint Cache' : 'com.example.lumenpaint',
            place: isWindows
              ? 'C:\\Users\\Sam\\AppData\\Local\\Lumen Paint Cache'
              : '/Users/sam/Library/Caches/com.example.lumenpaint',
            size: mb(311),
            state: 'gone',
            isInQuarantine: false,
          },
        ],
      },
      {
        id: 'old-2',
        appName: 'Birch Mail',
        date: '2026-11-30T20:47:00',
        uninstallerRan: isWindows,
        wasInterrupted: false,
        items: [
          {
            id: 'c',
            name: 'Birch Mail',
            place: isWindows
              ? 'C:\\Users\\Sam\\AppData\\Roaming\\Birch Mail'
              : '/Users/sam/Library/Application Support/Birch Mail',
            size: mb(24),
            state: 'returned',
            isInQuarantine: false,
          },
        ],
      },
    ],
  };
}

/**
 * @param {string} appName The app.
 * @returns {import('../src/features/review/ReviewScreen.jsx').PlanView} Its plan.
 */
function windowsPlan(appName) {
  const base = { kind: /** @type {const} */ ('file'), needsAdmin: false, sharedWith: [] };
  return {
    id: 'plan',
    appId: 'app',
    appName,
    isListComplete: true,
    unreadable: [],
    refused: 0,
    uninstaller: {
      kind: 'command',
      command: `C:\\Program Files\\${appName}\\unins000.exe`,
      needsAdmin: true,
    },
    items: [
      {
        ...base,
        id: 'roaming',
        name: appName,
        place: `C:\\Users\\Sam\\AppData\\Roaming\\${appName}`,
        reason: { code: 'sameName' },
        confidence: 'exact',
        isTicked: true,
        size: mb(210),
      },
      {
        ...base,
        id: 'logs',
        name: appName,
        place: `C:\\ProgramData\\${appName}`,
        reason: { code: 'sameName' },
        confidence: 'exact',
        isTicked: true,
        needsAdmin: true,
        size: mb(18),
      },
      {
        ...base,
        id: 'registry',
        kind: 'registry',
        name: appName,
        place: `HKEY_CURRENT_USER\\Software\\Lantern Works\\${appName}`,
        reason: { code: 'inPublisherFolder', value: 'lanternworks' },
        confidence: 'exact',
        isTicked: true,
        size: { kind: 'known', bytes: 0 },
      },
      {
        ...base,
        id: 'shared',
        name: 'Lantern Works',
        place: 'C:\\Users\\Sam\\AppData\\Local\\Lantern Works',
        reason: { code: 'publisher', value: 'lanternworks' },
        sharedWith: ['Harbor Tasks'],
        confidence: 'likely',
        isTicked: false,
        size: mb(12),
      },
      {
        ...base,
        id: 'weak-1',
        name: `${appName} Templates`,
        place: `C:\\Users\\Sam\\AppData\\Local\\${appName} Templates`,
        reason: { code: 'containsName' },
        confidence: 'weak',
        isTicked: false,
        size: mb(4),
      },
      {
        ...base,
        id: 'weak-2',
        name: `${appName.toLowerCase()}-data`,
        place: `C:\\ProgramData\\${appName.toLowerCase()}-data`,
        reason: { code: 'containsName' },
        confidence: 'weak',
        isTicked: false,
        needsAdmin: true,
        size: { kind: 'unknown' },
      },
    ],
  };
}

/**
 * @param {string} appName The app.
 * @returns {import('../src/features/review/ReviewScreen.jsx').PlanView} Its plan.
 */
function macosPlan(appName) {
  const bundleId = `com.example.${appName.replace(/\W/g, '').toLowerCase()}`;
  const library = '/Users/sam/Library';
  const base = {
    kind: /** @type {const} */ ('file'),
    needsAdmin: false,
    sharedWith: [],
    confidence: /** @type {const} */ ('exact'),
    isTicked: true,
  };
  return {
    id: 'plan',
    appId: 'app',
    appName,
    isListComplete: true,
    unreadable: [],
    refused: 0,
    uninstaller: null,
    items: [
      {
        ...base,
        id: 'bundle',
        name: `${appName}.app`,
        place: `/Applications/${appName}.app`,
        reason: { code: 'bundle' },
        size: mb(188),
      },
      {
        ...base,
        id: 'support',
        name: bundleId,
        place: `${library}/Application Support/${bundleId}`,
        reason: { code: 'identifier', value: bundleId },
        size: mb(96),
      },
      {
        ...base,
        id: 'container',
        name: bundleId,
        place: `${library}/Containers/${bundleId}`,
        reason: { code: 'identifier', value: bundleId },
        size: { kind: 'unknown' },
      },
      {
        ...base,
        id: 'preferences',
        name: `${bundleId}.plist`,
        place: `${library}/Preferences/${bundleId}.plist`,
        reason: { code: 'identifier', value: bundleId },
        size: { kind: 'known', bytes: 4_100 },
      },
      {
        ...base,
        id: 'weak-1',
        name: `${appName} Templates`,
        place: `${library}/Application Support/${appName} Templates`,
        reason: { code: 'containsName' },
        confidence: 'weak',
        isTicked: false,
        size: mb(4),
      },
    ],
  };
}
