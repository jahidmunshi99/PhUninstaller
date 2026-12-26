/** @file The settings, in a dialog over the open screen. */
import { useTranslation } from 'react-i18next';
import {
  Dialog,
  Heading,
  Label,
  Modal,
  ModalOverlay,
  Radio,
  RadioGroup,
} from 'react-aria-components';
import { Button } from '../../components/Button.jsx';
import { Switch } from '../../components/Switch.jsx';
import { FullDiskAccess } from './FullDiskAccess.jsx';
import { OwnUpdate } from './OwnUpdate.jsx';
import { SettingCard } from './SettingCard.jsx';

const THEMES = /** @type {const} */ (['system', 'light', 'dark']);

/**
 * Shows the settings and the version. Escape and a press beside the dialog close it.
 *
 * @param {object} props What to show.
 * @param {import('../../lib/schemas.js').Settings} props.settings The settings now.
 * @param {string} props.version Version of the app.
 * @param {import('../../lib/ipc.js').EngineProblem | null} props.problem Why reading or saving failed.
 * @param {import('./OwnUpdate.jsx').OwnCheck} props.ownCheck What is known about newer versions.
 * @param {() => void} props.onOwnLook Asks for a newer version.
 * @param {(settings: import('../../lib/schemas.js').Settings) => void} props.onChange Saves a change.
 * @param {() => void} props.onClose Closes the dialog.
 * @returns {import('react').ReactElement} The dialog.
 */
export function SettingsDialog({
  settings,
  version,
  problem,
  ownCheck,
  onOwnLook,
  onChange,
  onClose,
}) {
  const { t } = useTranslation();
  return (
    <ModalOverlay
      isOpen
      isDismissable
      onOpenChange={(isOpen) => !isOpen && onClose()}
      className="bg-backdrop fixed inset-0 z-20 flex items-center justify-center p-6"
    >
      <Modal className="bg-chrome rounded-dialog flex max-h-full w-full max-w-3xl flex-col overflow-hidden shadow-2xl forced-colors:border">
        <Dialog className="flex min-h-0 flex-col outline-none">
          <Heading
            slot="title"
            className="text-title shrink-0 border-b px-6 py-5 text-center font-bold"
          >
            {t('nav.settings')}
          </Heading>
          <div className="flex min-h-0 flex-col gap-4 overflow-y-auto p-6">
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
              className="card flex shrink-0 flex-wrap items-center gap-x-6 gap-y-2 px-5 py-4"
            >
              <Label className="text-strong mr-auto font-semibold">{t('settings.theme')}</Label>
              {THEMES.map((theme) => (
                <Radio
                  key={theme}
                  value={theme}
                  className="group relative flex items-center gap-2 py-1"
                >
                  <span className="border-control group-data-selected:border-accent group-data-focus-visible:outline-accent size-4 rounded-full border outline-2 outline-offset-2 outline-transparent group-data-selected:border-[5px]" />
                  {t(`settings.themes.${theme}`)}
                </Radio>
              ))}
            </RadioGroup>
            <SettingCard
              title={t('settings.expert.title')}
              text={t('settings.expert.text')}
              control={
                <Switch
                  aria-label={t('settings.expert.title')}
                  isSelected={settings.isExpert}
                  onChange={(isExpert) => onChange({ ...settings, isExpert })}
                />
              }
            />
            <OwnUpdate
              version={version}
              isAllowed={settings.checksForUpdates}
              check={ownCheck}
              onChange={(checksForUpdates) => onChange({ ...settings, checksForUpdates })}
              onLook={onOwnLook}
            />
            <FullDiskAccess />
          </div>
          <div className="bg-pane flex shrink-0 justify-end border-t px-6 py-4">
            <Button look="primary" size="large" onPress={onClose}>
              {t('settings.done')}
            </Button>
          </div>
        </Dialog>
      </Modal>
    </ModalOverlay>
  );
}
