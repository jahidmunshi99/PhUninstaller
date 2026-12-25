/**
 * @file The clickable designs of Phase 1. They show the real components of the app with made-up
 * apps, so that the owner can try them before the engine behind them exists.
 */
import { useEffect, useRef, useState } from 'react';
import { Sidebar } from '../src/components/Sidebar.jsx';
import { AppsScreen } from '../src/features/apps/AppsScreen.jsx';
import { HistoryScreen } from '../src/features/history/HistoryScreen.jsx';
import { features } from '../src/features/index.js';
import { PlannedScreen } from '../src/features/planned/PlannedScreen.jsx';
import { ResultScreen } from '../src/features/review/ResultScreen.jsx';
import { ReviewScreen } from '../src/features/review/ReviewScreen.jsx';
import { SettingsScreen } from '../src/features/settings/SettingsScreen.jsx';
import { PlatformProvider } from '../src/lib/platform.js';
import { applyTheme } from '../src/lib/theme.js';
import { sampleData } from './sample-data.js';

const WIDTH = 1100;
const HEIGHT = 720;

/**
 * The page: a choice of system and theme, and the window below.
 *
 * @returns {import('react').ReactElement} The page.
 */
export function DesignPage() {
  const start = new URLSearchParams(location.search);
  const [platform, setPlatform] = useState(
    /** @type {'windows' | 'macos'} */ (start.get('system') === 'macos' ? 'macos' : 'windows'),
  );
  const [theme, setTheme] = useState(
    /** @type {'light' | 'dark'} */ (start.get('theme') === 'dark' ? 'dark' : 'light'),
  );
  const [scale, setScale] = useState(1);
  const frame = useRef(/** @type {HTMLDivElement | null} */ (null));

  useEffect(() => applyTheme(theme), [theme]);
  useEffect(() => {
    const element = frame.current;
    if (!element) return undefined;
    const observer = new ResizeObserver(() => setScale(Math.min(1, element.clientWidth / WIDTH)));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  return (
    <div className="stage">
      <header className="flex flex-wrap items-center gap-x-6 gap-y-2">
        <p className="mr-auto max-w-xl">
          <strong className="font-semibold">Screen designs for Phase 1.</strong> Select an app and
          press Uninstall to go through all four screens. The apps are made up and nothing is
          removed.
        </p>
        <Choice
          label="System"
          value={platform}
          onChange={setPlatform}
          options={{ windows: 'Windows', macos: 'macOS' }}
        />
        <Choice
          label="Theme"
          value={theme}
          onChange={setTheme}
          options={{ light: 'Light', dark: 'Dark' }}
        />
      </header>
      <div ref={frame} style={{ height: HEIGHT * scale }}>
        <div className="stage-window" style={{ transform: `scale(${scale})` }}>
          <PlatformProvider value={platform}>
            <Window key={platform} platform={platform} theme={theme} onTheme={setTheme} />
          </PlatformProvider>
        </div>
      </div>
    </div>
  );
}

/**
 * Two buttons, one of them pressed.
 *
 * @template {string} T
 * @param {{ label: string, value: T, options: Record<T, string>, onChange: (value: T) => void }} props
 *   What is chosen, from what, and what to do on a change.
 * @returns {import('react').ReactElement} The choice.
 */
function Choice({ label, value, options, onChange }) {
  return (
    <div
      role="group"
      aria-label={label}
      className="rounded-control border-control flex border p-0.5"
    >
      {
        /** @type {T[]} */ (Object.keys(options)).map((option) => (
          <button
            key={option}
            type="button"
            aria-pressed={option === value}
            onClick={() => onChange(option)}
            className="focus-ring aria-pressed:bg-accent aria-pressed:text-on-accent rounded-[4px] px-3 py-1"
          >
            {options[option]}
          </button>
        ))
      }
    </div>
  );
}

/**
 * The window of the app with the four designed screens.
 *
 * @param {{ platform: 'windows' | 'macos', theme: 'light' | 'dark', onTheme: (theme: 'light' | 'dark') => void }} props
 *   The system, and the theme with a way to change it.
 * @returns {import('react').ReactElement} The window.
 */
function Window({ platform, theme, onTheme }) {
  const [data] = useState(() => sampleData(platform));
  const [screen, setScreen] = useState(
    /** @type {import('../src/components/Sidebar.jsx').ScreenId | 'review' | 'result'} */ ('apps'),
  );
  const [appName, setAppName] = useState('');
  const [removed, setRemoved] = useState(/** @type {string[]} */ ([]));
  const [results, setResults] = useState(
    /** @type {import('../src/features/review/ResultScreen.jsx').ResultItem[]} */ ([]),
  );
  const [entries, setEntries] = useState(data.history);

  const plan = data.plan(appName);

  /** @param {string[]} itemIds What the user chose. */
  const confirm = (itemIds) => {
    const items = plan.items
      .filter((item) => itemIds.includes(item.id))
      .map((item) => ({
        ...item,
        size: item.size ?? { kind: /** @type {const} */ ('unknown') },
        left: data.leftInPlace[item.id] ?? null,
      }));
    const moved = items.filter((item) => !item.left);
    setResults(items);
    setRemoved([...removed, appName]);
    if (moved.length > 0) {
      setEntries([
        {
          id: `new-${entries.length}`,
          appName,
          date: '2026-12-24T14:30:00',
          uninstallerRan: plan.uninstaller !== null,
          wasInterrupted: false,
          items: moved.map((item) => ({
            ...item,
            state: /** @type {const} */ ('moved'),
            isInQuarantine: item.needsAdmin,
          })),
        },
        ...entries,
      ]);
    }
    setScreen('result');
  };

  /**
   * Marks items as put back.
   *
   * @param {string} entryId The removal.
   * @param {string[]} itemIds The items to put back.
   * @returns {void}
   */
  const putBack = (entryId, itemIds) =>
    setEntries(
      entries.map((entry) =>
        entry.id === entryId
          ? {
              ...entry,
              items: entry.items.map((item) =>
                itemIds.includes(item.id) ? { ...item, state: 'returned' } : item,
              ),
            }
          : entry,
      ),
    );

  const planned = features.find((feature) => feature.id === screen);
  return (
    <div className="flex min-h-0 flex-1">
      <Sidebar
        current={screen === 'review' || screen === 'result' ? 'apps' : screen}
        onOpen={setScreen}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        {screen === 'apps' && (
          <AppsScreen
            list={{
              ...data.list,
              apps: data.list.apps.filter((app) => !removed.includes(app.name)),
            }}
            loadDetails={data.details}
            onOpenFolder={() => Promise.resolve()}
            onRefresh={() => {}}
            onStop={() => {}}
            onUninstall={(app) => {
              setAppName(app.name);
              setScreen('review');
            }}
          />
        )}
        {screen === 'review' && (
          <ReviewScreen plan={plan} onCancel={() => setScreen('apps')} onConfirm={confirm} />
        )}
        {screen === 'result' && (
          <ResultScreen
            appName={appName}
            items={results}
            next={{ ...plan, items: plan.items.filter((item) => data.leftInPlace[item.id]) }}
            onNext={() => setScreen('review')}
            onHistory={() => setScreen('history')}
            onClose={() => setScreen('apps')}
          />
        )}
        {screen === 'history' && (
          <HistoryScreen
            entries={entries}
            openId={entries[0]?.id}
            onPutBack={putBack}
            onPurge={() => {}}
          />
        )}
        {screen === 'settings' && (
          <SettingsScreen
            settings={{ theme }}
            version="0.1.0"
            problem={null}
            onChange={(settings) => onTheme(settings.theme === 'dark' ? 'dark' : 'light')}
          />
        )}
        {planned && screen !== 'apps' && screen !== 'history' && (
          <PlannedScreen feature={planned} />
        )}
      </main>
    </div>
  );
}
