/** @file The window: side bar and the open screen. */
import { CircleAlert } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './components/Button.jsx';
import { Notice } from './components/Notice.jsx';
import { Sidebar } from './components/Sidebar.jsx';
import { AppsScreen } from './features/apps/AppsScreen.jsx';
import { useAppList } from './features/apps/useAppList.js';
import { FoundScreen } from './features/found/FoundScreen.jsx';
import { useFound } from './features/found/useFound.js';
import { StartupPage } from './features/startup/StartupScreen.jsx';
import { NewVersion, useOwnUpdate } from './features/settings/OwnUpdate.jsx';
import { UpdatesScreen } from './features/updates/UpdatesScreen.jsx';
import { useUpdates } from './features/updates/useUpdates.js';
import { HistoryPage } from './features/history/HistoryPage.jsx';
import { RemovalScreen } from './features/review/RemovalScreen.jsx';
import { SettingsDialog } from './features/settings/SettingsDialog.jsx';
import {
  choosePlan,
  getAppDetails,
  getAppInfo,
  getSettings,
  saveSettings,
  showAppFolder,
  openUpdatePage,
} from './lib/ipc.js';
import { ExpertProvider } from './lib/expert.js';
import { PlatformProvider } from './lib/platform.js';
import { applyTheme } from './lib/theme.js';

/** @typedef {import('./lib/schemas.js').Settings} Settings */
/** @typedef {import('./lib/ipc.js').EngineProblem} EngineProblem */

// Until the settings are read, nobody is asked for a new version.
/** @type {Settings} */
const DEFAULTS = { theme: 'system', isExpert: false, checksForUpdates: false };

/**
 * The whole app.
 *
 * @returns {import('react').ReactElement | null} The app, or nothing for the moment of the start.
 */
export function App() {
  const { t } = useTranslation();
  const [info, setInfo] = useState(/** @type {import('./lib/schemas.js').AppInfo | null} */ (null));
  const [isBroken, setBroken] = useState(false);
  const [screen, setScreen] = useState(
    /** @type {import('./components/Sidebar.jsx').ScreenId} */ ('apps'),
  );
  const [showsSettings, setShowsSettings] = useState(false);
  const [removed, setRemoved] = useState(
    /** @type {import('./features/review/RemovalScreen.jsx').Subject | null} */ (null),
  );
  const [choosing, setChoosing] = useState(
    /** @type {{ isBusy: boolean, problem: string | null }} */ ({ isBusy: false, problem: null }),
  );
  const [isWorking, setWorking] = useState(false);
  const { settings, problem, change } = useSettings();
  // Kept here, so that the list is still there after a look at another screen.
  const { list, refresh, stop } = useAppList(info !== null);
  const leftovers = useFound('leftovers');
  const cleanup = useFound('cleanup');
  const extensions = useFound('extensions');
  const updates = useUpdates();
  const ownUpdate = useOwnUpdate(settings.checksForUpdates);
  const [isLater, setLater] = useState(false);
  const { forget: forgetLeftovers } = leftovers;
  const { forget: forgetCleanup } = cleanup;
  const { forget: forgetExtensions } = extensions;
  const { forget: forgetUpdates } = updates;
  // Expert mode changes what is listed.
  useEffect(forgetLeftovers, [forgetLeftovers, settings.isExpert]);

  const onWorking = useCallback(
    /** @type {(isNow: boolean) => void} */
    (isNow) => {
      setWorking(isNow);
      // The removed app must not stay in the list.
      if (isNow) return;
      refresh();
      forgetLeftovers();
      forgetCleanup();
      forgetExtensions();
      forgetUpdates();
    },
    [refresh, forgetLeftovers, forgetCleanup, forgetExtensions, forgetUpdates],
  );

  const start = useCallback(() => {
    getAppInfo().then(
      (answer) => {
        setInfo(answer);
        setBroken(false);
      },
      () => setBroken(true),
    );
  }, []);
  useEffect(start, [start]);

  const found = { leftovers, cleanup, extensions };
  const lookedAt = screen === 'cleanup' || screen === 'extensions' ? screen : 'leftovers';
  const { ticked } = found[lookedAt];
  // The screens are drawn again only when what they are given changes, so these stay the same.
  const uninstall = useCallback(
    /** @type {(app: import('./features/apps/app-list.js').AppItem) => void} */
    ({ id, name, icon }) => setRemoved({ about: 'app', name, appId: id, icon }),
    [],
  );
  const review = useCallback(() => {
    setChoosing({ isBusy: true, problem: null });
    choosePlan(lookedAt, [...ticked]).then(
      (plan) => {
        setChoosing({ isBusy: false, problem: null });
        setRemoved({
          about: lookedAt,
          name: plan.appName || t(`about.${lookedAt}.name`),
          plan,
        });
      },
      (problem) => setChoosing({ isBusy: false, problem: problem.code }),
    );
  }, [lookedAt, ticked, t]);
  const { isExpert } = settings;
  const expert = useMemo(
    () => ({
      isExpert,
      onChange: (/** @type {boolean} */ isNow) => change({ isExpert: isNow }),
    }),
    [isExpert, change],
  );

  if (isBroken) {
    return (
      <main className="flex h-full">
        <Notice
          icon={CircleAlert}
          title={t('broken.title')}
          action={<Button onPress={start}>{t('broken.again')}</Button>}
        >
          <p>{t('broken.text')}</p>
        </Notice>
      </main>
    );
  }
  if (!info) return null;

  /** @type {import('./components/Sidebar.jsx').ScreenId | null} */
  const removalScreen = removed && (removed.about === 'app' ? 'apps' : removed.about);
  const newVersion = ownUpdate.check.found?.isNewer && ownUpdate.check.found.newest;

  return (
    <PlatformProvider value={info.platform}>
      <ExpertProvider value={expert}>
        <div className="flex h-full">
          <Sidebar
            current={showsSettings ? 'settings' : screen}
            version={info.version}
            onOpen={(id) => {
              if (id === 'settings') {
                setShowsSettings(true);
                return;
              }
              setScreen(id);
              setChoosing((before) => ({ ...before, problem: null }));
              // The review and the result wait while another screen is open. Only a second press on
              // the open screen goes back to the list, and never while a removal is running.
              if (id === screen && !isWorking) setRemoved(null);
            }}
          />
          <main className="flex min-w-0 flex-1 flex-col">
            {newVersion && !isLater && !showsSettings && (
              <NewVersion version={newVersion} own={ownUpdate} onLater={() => setLater(true)} />
            )}
            {problem && !showsSettings && (
              <p role="alert" className="text-danger shrink-0 border-b px-5 py-2">
                {t(`problem.${problem.code}`)}
              </p>
            )}
            {removed && (
              <div
                key={removed.plan?.id ?? removed.appId}
                className={screen === removalScreen ? 'contents' : 'hidden'}
              >
                <RemovalScreen
                  subject={removed}
                  onWorking={onWorking}
                  onHistory={() => {
                    setScreen('history');
                    setRemoved(null);
                  }}
                  onClose={() => setRemoved(null)}
                />
              </div>
            )}
            {screen === 'apps' && screen !== removalScreen && (
              <AppsScreen
                list={list}
                loadDetails={getAppDetails}
                onOpenFolder={showAppFolder}
                onRefresh={refresh}
                onStop={stop}
                onUninstall={uninstall}
              />
            )}
            {screen === 'history' && <HistoryPage onChange={refresh} />}
            {screen === 'startup' && <StartupPage isBusy={isWorking} />}
            {(screen === 'leftovers' || screen === 'cleanup' || screen === 'extensions') &&
              screen !== removalScreen && (
                <FoundScreen
                  key={screen}
                  feature={screen}
                  list={found[screen].list}
                  ticked={found[screen].ticked}
                  problem={choosing.problem}
                  isBusy={isWorking || choosing.isBusy}
                  onLook={found[screen].look}
                  onStop={found[screen].stop}
                  onTick={found[screen].onTick}
                  onReview={review}
                />
              )}
            {screen === 'updates' && (
              <UpdatesScreen
                list={updates.list}
                onLook={updates.look}
                onStop={updates.stop}
                onOpen={openUpdatePage}
              />
            )}
          </main>
        </div>
        {showsSettings && (
          <SettingsDialog
            settings={settings}
            version={info.version}
            problem={problem}
            own={ownUpdate}
            onChange={change}
            onClose={() => setShowsSettings(false)}
          />
        )}
      </ExpertProvider>
    </PlatformProvider>
  );
}

/**
 * Reads the settings once, applies them and saves changes. If saving fails, the old settings come
 * back, so that the screen never shows something that is not saved.
 *
 * @returns {{ settings: Settings, problem: EngineProblem | null, change: (part: Partial<Settings>) => void }}
 *   The settings, the last problem, and a way to change them.
 */
function useSettings() {
  const [settings, setSettings] = useState(DEFAULTS);
  const [problem, setProblem] = useState(/** @type {EngineProblem | null} */ (null));

  useEffect(() => {
    getSettings().then(setSettings, setProblem);
  }, []);
  useEffect(() => applyTheme(settings.theme), [settings.theme]);

  const now = useRef(settings);
  useEffect(() => {
    now.current = settings;
  }, [settings]);
  const change = useCallback((/** @type {Partial<Settings>} */ part) => {
    const before = now.current;
    const next = { ...before, ...part };
    setSettings(next);
    saveSettings(next).then(
      (saved) => {
        setSettings(saved);
        setProblem(null);
      },
      (error) => {
        setSettings(before);
        setProblem(error);
      },
    );
  }, []);
  return { settings, problem, change };
}
