/** @file The window: side bar and the open screen. */
import { CircleAlert } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from './components/Button.jsx';
import { Notice } from './components/Notice.jsx';
import { Sidebar } from './components/Sidebar.jsx';
import { AppsScreen } from './features/apps/AppsScreen.jsx';
import { useAppList } from './features/apps/useAppList.js';
import { features } from './features/index.js';
import { PlannedScreen } from './features/planned/PlannedScreen.jsx';
import { PreviewScreen } from './features/review/PreviewScreen.jsx';
import { SettingsScreen } from './features/settings/SettingsScreen.jsx';
import { getAppDetails, getAppInfo, getSettings, saveSettings, showAppFolder } from './lib/ipc.js';
import { PlatformProvider } from './lib/platform.js';
import { applyTheme } from './lib/theme.js';

/** @typedef {import('./lib/schemas.js').Settings} Settings */
/** @typedef {import('./lib/ipc.js').EngineProblem} EngineProblem */

/** @type {Settings} */
const DEFAULTS = { theme: 'system' };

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
  const [previewed, setPreviewed] = useState(
    /** @type {import('./features/apps/app-list.js').AppItem | null} */ (null),
  );
  const { settings, problem, change } = useSettings();
  // Kept here, so that the list is still there after a look at another screen.
  const { list, refresh, stop } = useAppList(info !== null);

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
  return (
    <PlatformProvider value={info.platform}>
      <div className="flex h-full">
        <Sidebar
          current={screen}
          onOpen={(id) => {
            setScreen(id);
            setPreviewed(null);
          }}
        />
        <main className="flex min-w-0 flex-1 flex-col">
          {screen === 'apps' && previewed && (
            <PreviewScreen app={previewed} onClose={() => setPreviewed(null)} />
          )}
          {screen === 'apps' && !previewed && (
            <AppsScreen
              list={list}
              loadDetails={getAppDetails}
              onOpenFolder={showAppFolder}
              onRefresh={refresh}
              onStop={stop}
              onPreview={setPreviewed}
            />
          )}
          {feature && screen !== 'apps' && <PlannedScreen feature={feature} />}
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
