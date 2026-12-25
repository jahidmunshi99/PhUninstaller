/** @file The window: side bar and the open screen. */
import { CircleAlert } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './components/Button.jsx';
import { Notice } from './components/Notice.jsx';
import { Sidebar } from './components/Sidebar.jsx';
import { AppsScreen } from './features/apps/AppsScreen.jsx';
import { useAppList } from './features/apps/useAppList.js';
import { FoundScreen } from './features/found/FoundScreen.jsx';
import { useFound } from './features/found/useFound.js';
import { features } from './features/index.js';
import { StartupPage } from './features/startup/StartupScreen.jsx';
import { PlannedScreen } from './features/planned/PlannedScreen.jsx';
import { HistoryPage } from './features/history/HistoryPage.jsx';
import { RemovalScreen } from './features/review/RemovalScreen.jsx';
import { SettingsScreen } from './features/settings/SettingsScreen.jsx';
import {
  choosePlan,
  getAppDetails,
  getAppInfo,
  getSettings,
  saveSettings,
  showAppFolder,
} from './lib/ipc.js';
import { PlatformProvider } from './lib/platform.js';
import { applyTheme } from './lib/theme.js';

/** @typedef {import('./lib/schemas.js').Settings} Settings */
/** @typedef {import('./lib/ipc.js').EngineProblem} EngineProblem */

/** The screens that are there. The others say when they come. */
const BUILT = ['apps', 'leftovers', 'cleanup', 'startup', 'extensions', 'history'];

/** @type {Settings} */
const DEFAULTS = { theme: 'system', isExpert: false };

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
  const { forget: forgetLeftovers } = leftovers;
  const { forget: forgetCleanup } = cleanup;
  const { forget: forgetExtensions } = extensions;
  // Expert mode changes what is listed.
  useEffect(forgetLeftovers, [forgetLeftovers, settings.isExpert]);

  const onWorking = useCallback(
    /** @param {boolean} isNow If a removal is going on. */
    (isNow) => {
      setWorking(isNow);
      // The removed app must not stay in the list.
      if (isNow) return;
      refresh();
      forgetLeftovers();
      forgetCleanup();
      forgetExtensions();
    },
    [refresh, forgetLeftovers, forgetCleanup, forgetExtensions],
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

  const feature = features.find(({ id }) => id === screen);
  /** @type {import('./components/Sidebar.jsx').ScreenId | null} */
  const removalScreen = removed && (removed.about === 'app' ? 'apps' : removed.about);
  const found = { leftovers, cleanup, extensions };

  /**
   * Lets the engine make a plan of the choice, and opens its review.
   *
   * @param {keyof typeof found} about Which scan it is.
   * @returns {void}
   */
  const review = (about) => {
    setChoosing({ isBusy: true, problem: null });
    choosePlan(about, [...found[about].ticked]).then(
      (plan) => {
        setChoosing({ isBusy: false, problem: null });
        setRemoved({ about, name: plan.appName || t(`about.${about}.name`), plan });
      },
      (problem) => setChoosing({ isBusy: false, problem: problem.code }),
    );
  };
  return (
    <PlatformProvider value={info.platform}>
      <div className="flex h-full">
        <Sidebar
          current={screen}
          onOpen={(id) => {
            setScreen(id);
            setChoosing((before) => ({ ...before, problem: null }));
            // The review and the result wait while another screen is open. Only a second press on
            // the open screen goes back to the list, and never while a removal is running.
            if (id === screen && !isWorking) setRemoved(null);
          }}
        />
        <main className="flex min-w-0 flex-1 flex-col">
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
              onUninstall={({ id, name, icon }) =>
                setRemoved({ about: 'app', name, appId: id, icon })
              }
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
                onReview={() => review(screen)}
              />
            )}
          {feature && !BUILT.includes(feature.id) && <PlannedScreen feature={feature} />}
          {!feature && (
            <SettingsScreen
              settings={settings}
              version={info.version}
              problem={problem}
              onChange={change}
            />
          )}
        </main>
      </div>
    </PlatformProvider>
  );
}

/**
 * Reads the settings once, applies them and saves changes. If saving fails, the old settings come
 * back, so that the screen never shows something that is not saved.
 *
 * @returns {{ settings: Settings, problem: EngineProblem | null, change: (next: Settings) => void }}
 *   The settings, the last problem, and a way to change them.
 */
function useSettings() {
  const [settings, setSettings] = useState(DEFAULTS);
  const [problem, setProblem] = useState(/** @type {EngineProblem | null} */ (null));

  useEffect(() => {
    getSettings().then(setSettings, setProblem);
  }, []);
  useEffect(() => applyTheme(settings.theme), [settings.theme]);

  /** @param {Settings} next The new settings. */
  const change = (next) => {
    const before = settings;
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
  };
  return { settings, problem, change };
}
