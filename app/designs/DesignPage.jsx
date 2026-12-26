/**
 * @file The clickable designs of Phases 1 and 5 to 7. They show the real components of the app with made-up
 * apps, so that the owner can try them before the engine behind them exists.
 */
import { useEffect, useRef, useState } from 'react';
import { Sidebar } from '../src/components/Sidebar.jsx';
import { AppsScreen } from '../src/features/apps/AppsScreen.jsx';
import { HistoryScreen } from '../src/features/history/HistoryScreen.jsx';
import { NOT_LOOKED, tick } from '../src/features/found/found-list.js';
import { FoundScreen } from '../src/features/found/FoundScreen.jsx';
import { ResultScreen } from '../src/features/review/ResultScreen.jsx';
import { ReviewScreen } from '../src/features/review/ReviewScreen.jsx';
import { StartupScreen } from '../src/features/startup/StartupScreen.jsx';
import { SettingsDialog } from '../src/features/settings/SettingsDialog.jsx';
import { NOT_ASKED, NOT_STARTED } from '../src/features/settings/OwnUpdate.jsx';
import { UpdatesScreen } from '../src/features/updates/UpdatesScreen.jsx';
import { NOT_ASKED as NO_UPDATES } from '../src/features/updates/useUpdates.js';
import { ExpertProvider } from '../src/lib/expert.js';
import { PlatformProvider } from '../src/lib/platform.js';
import { applyTheme } from '../src/lib/theme.js';
import { sampleData, sampleFound, sampleStartup, sampleUpdates } from './sample-data.js';

const WIDTH = 1200;
const HEIGHT = 780;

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
          <strong className="font-semibold">Screen designs of PhUninstaller.</strong> The apps are
          made up and nothing is removed.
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
  const [data] = useState(() => ({
    ...sampleData(platform),
    found: sampleFound(platform),
    startup: sampleStartup(platform),
    updates: sampleUpdates(platform),
  }));
  const [screen, setScreen] = useState(
    /** @type {import('../src/components/Sidebar.jsx').ScreenId | 'review' | 'result'} */ ('apps'),
  );
  const [showsSettings, setShowsSettings] = useState(false);
  const [appName, setAppName] = useState('');
  const [title, setTitle] = useState('');
  const [hasUpdates, setHasUpdates] = useState(false);
  const [isExpert, setExpert] = useState(false);
  const [looked, setLooked] = useState(/** @type {string[]} */ ([]));
  const [ticked, setTicked] = useState(/** @type {ReadonlySet<string>} */ (new Set()));
  const [about, setAbout] = useState(/** @type {import('../src/lib/schemas.js').About} */ ('app'));
  const [removed, setRemoved] = useState(/** @type {string[]} */ ([]));
  const [results, setResults] = useState(
    /** @type {import('../src/features/review/ResultScreen.jsx').ResultItem[]} */ ([]),
  );
  const [startup, setStartup] = useState(data.startup);
  const [entries, setEntries] = useState(data.history);

  /**
   * What a scan found, as far as the settings show it.
   *
   * @param {keyof typeof data.found} feature Which scan.
   * @returns {import('../src/features/found/found-list.js').FoundList} The list.
   */
  const listOf = (feature) => {
    if (!looked.includes(feature)) return NOT_LOOKED;
    const list = data.found[feature];
    const groups = list.groups.filter(({ kind }) => isExpert || kind.code !== 'unknown');
    return { ...list, groups };
  };
  /** @returns {import('../src/features/review/ReviewScreen.jsx').PlanView} The plan. */
  const makePlan = () => {
    if (about === 'app') return data.plan(appName);
    const { groups, sizes } = listOf(about);
    const chosen = groups.filter(({ items }) => items.some((item) => ticked.has(item.id)));
    const [only] = chosen;
    return {
      id: about,
      about,
      appId: null,
      appName: chosen.length === 1 && only && 'name' in only.kind ? only.kind.name : '',
      uninstaller: null,
      items: chosen
        .flatMap((group) => group.items)
        .filter((item) => ticked.has(item.id))
        .map((item) => ({ ...item, isTicked: true, size: sizes[item.id] ?? null })),
      isListComplete: true,
      unreadable: [],
      refused: 0,
    };
  };
  const plan = makePlan();
  const start = about === 'app' ? 'apps' : about;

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
    setLooked([]);
    setTicked(new Set());
    if (moved.length > 0) {
      setEntries([
        {
          id: `new-${entries.length}`,
          about,
          appName: plan.appName,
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

  return (
    <ExpertProvider value={{ isExpert, onChange: setExpert }}>
      <div className="flex min-h-0 flex-1">
        <Sidebar
          version="1.0.0"
          current={
            showsSettings ? 'settings' : screen === 'review' || screen === 'result' ? start : screen
          }
          onOpen={(id) => {
            if (id === 'settings') {
              setShowsSettings(true);
              return;
            }
            setScreen(id);
            setTicked(new Set());
          }}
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
                setAbout('app');
                setAppName(app.name);
                setTitle(app.name);
                setScreen('review');
              }}
            />
          )}
          {screen === 'review' && (
            <ReviewScreen plan={plan} onCancel={() => setScreen(start)} onConfirm={confirm} />
          )}
          {screen === 'result' && (
            <ResultScreen
              about={about}
              appName={title}
              items={results}
              next={
                about === 'app'
                  ? { ...plan, items: plan.items.filter((item) => data.leftInPlace[item.id]) }
                  : null
              }
              onNext={() => setScreen('review')}
              onHistory={() => setScreen('history')}
              onClose={() => setScreen(start)}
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
          {screen === 'startup' && (
            <StartupScreen
              list={startup}
              onRead={() => {}}
              onSettings={() => Promise.resolve()}
              onSwitch={({ id }, isOn) =>
                setStartup({
                  ...startup,
                  items: startup.items.map((item) =>
                    item.id === id ? { ...item, state: isOn ? 'on' : 'off' } : item,
                  ),
                })
              }
            />
          )}
          {(screen === 'leftovers' || screen === 'cleanup' || screen === 'extensions') && (
            <FoundScreen
              key={screen}
              feature={screen}
              list={listOf(screen)}
              ticked={ticked}
              onLook={() => setLooked([...looked, screen])}
              onStop={() => {}}
              onTick={(ids, isTicked) =>
                setTicked(tick(data.found[screen].groups, ticked, ids, isTicked))
              }
              onReview={() => {
                const { groups } = data.found[screen];
                const names = groups.flatMap(({ kind, items }) =>
                  'name' in kind && items.some((item) => ticked.has(item.id)) ? [kind.name] : [],
                );
                setTitle(names.length === 1 ? (names[0] ?? '') : 'several apps');
                setAbout(screen);
                setScreen('review');
              }}
            />
          )}
          {screen === 'updates' && (
            <UpdatesScreen
              list={hasUpdates ? data.updates : NO_UPDATES}
              onLook={() => setHasUpdates(true)}
              onStop={() => {}}
              onOpen={() => Promise.resolve()}
            />
          )}
        </main>
      </div>
      {showsSettings && (
        <SettingsDialog
          settings={{ theme, isExpert, checksForUpdates: false }}
          own={{
            check: NOT_ASKED,
            install: NOT_STARTED,
            look: () => {},
            start: () => {},
            stop: () => {},
          }}
          version="1.0.0"
          problem={null}
          onClose={() => setShowsSettings(false)}
          onChange={(settings) => {
            setExpert(settings.isExpert);
            onTheme(settings.theme === 'dark' ? 'dark' : 'light');
          }}
        />
      )}
    </ExpertProvider>
  );
}
