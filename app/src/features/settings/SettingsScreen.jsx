/** @file The settings. */
import { useTranslation } from 'react-i18next';
import { Label, Radio, RadioGroup } from 'react-aria-components';
import { Checkbox } from '../../components/Checkbox.jsx';
import { ScreenHeader } from '../../components/ScreenHeader.jsx';
import { OwnUpdate } from './OwnUpdate.jsx';
import { FullDiskAccess } from './FullDiskAccess.jsx';

const THEMES = /** @type {const} */ (['system', 'light', 'dark']);

/**
 * Shows the settings and the version.
 *
 * @param {object} props What to show.
 * @param {import('../../lib/schemas.js').Settings} props.settings The settings now.
 * @param {string} props.version Version of the app.
 * @param {import('../../lib/ipc.js').EngineProblem | null} props.problem Why reading or saving failed.
 * @param {import('./OwnUpdate.jsx').OwnCheck} props.ownCheck What is known about newer versions.
 * @param {() => void} props.onOwnLook Asks for a newer version.
 * @param {(settings: import('../../lib/schemas.js').Settings) => void} props.onChange Saves a change.
 * @returns {import('react').ReactElement} The screen.
 */
export function SettingsScreen({ settings, version, problem, ownCheck, onOwnLook, onChange }) {
  const { t } = useTranslation();
  return (
    <>
      <ScreenHeader title={t('nav.settings')} />
      <div className="flex flex-col gap-8 overflow-y-auto px-6 pb-8">
        {problem && (
          <p role="alert" className="text-danger">
            {t(`problem.${problem.code}`)}
          </p>
        )}
        <RadioGroup
          value={settings.theme}
          onChange={(theme) =>
            onChange({ ...settings, theme: /** @type {(typeof THEMES)[number]} */ (theme) })
          }
          className="flex flex-col gap-2"
        >
          <Label className="text-strong font-semibold">{t('settings.theme')}</Label>
          {THEMES.map((theme) => (
            <Radio
              key={theme}
              value={theme}
              className="group relative flex items-center gap-3 py-1"
            >
              <span className="border-control group-data-selected:border-accent group-data-focus-visible:outline-accent size-4 rounded-full border outline-2 outline-offset-2 outline-transparent group-data-selected:border-[5px]" />
              {t(`settings.themes.${theme}`)}
            </Radio>
          ))}
        </RadioGroup>
        <section className="flex max-w-xl flex-col gap-2">
          <h2 className="text-strong font-semibold">{t('settings.expert.title')}</h2>
          <Checkbox
            isSelected={settings.isExpert}
            onChange={(isExpert) => onChange({ ...settings, isExpert })}
          >
            {t('settings.expert.label')}
          </Checkbox>
          <p className="text-secondary">{t('settings.expert.text')}</p>
        </section>
        <OwnUpdate
          isAllowed={settings.checksForUpdates}
          check={ownCheck}
          onChange={(checksForUpdates) => onChange({ ...settings, checksForUpdates })}
          onLook={onOwnLook}
        />
        <FullDiskAccess />
        <section className="flex flex-col gap-1">
          <h2 className="text-strong font-semibold">{t('settings.about')}</h2>
          <p className="text-secondary select-text">{t('settings.version', { version })}</p>
          <p className="text-secondary">{t('settings.license')}</p>
        </section>
      </div>
    </>
  );
}
