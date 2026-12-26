/** @file The extensions of the browsers. They are only shown, and removed in the browser itself. */
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/Button.jsx';

/** @typedef {import('../../lib/schemas.js').BrowserProfile} BrowserProfile */

/** The page for extensions of each browser. No other program can open it. */
const PAGES = {
  chrome: 'chrome://extensions',
  edge: 'edge://extensions',
  brave: 'brave://extensions',
  firefox: 'about:addons',
};

/**
 * Lists every profile with its extensions.
 *
 * @param {{ browsers: BrowserProfile[] }} props The profiles.
 * @returns {import('react').ReactElement} The list.
 */
export function BrowserList({ browsers }) {
  return (
    <div className="flex flex-col gap-4">
      {browsers.map((profile) => (
        <Profile key={`${profile.browser} ${profile.profile}`} profile={profile} />
      ))}
    </div>
  );
}

/**
 * One profile, how its extensions are removed, and their names.
 *
 * @param {{ profile: BrowserProfile }} props The profile.
 * @returns {import('react').ReactElement} The section.
 */
function Profile({ profile }) {
  const { t } = useTranslation();
  const [isCopied, setCopied] = useState(false);
  const { extensions } = profile;
  const browser = t(`extensions.browser.names.${profile.browser}`);
  const page = PAGES[profile.browser];
  return (
    <section className="card shrink-0 px-5 py-4">
      <div className="flex items-start gap-3">
        <h2 className="text-strong mr-auto font-semibold break-words">
          {t('extensions.browser.title', { browser, profile: profile.profile })}
        </h2>
        <span className="text-secondary shrink-0">
          {t('extensions.browser.count', { count: extensions.length })}
        </span>
      </div>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <p className="text-small text-secondary">{t('extensions.browser.how', { browser })}</p>
        <code className="text-small select-text">{page}</code>
        <Button
          look="quiet"
          onPress={() =>
            navigator.clipboard.writeText(page).then(
              () => setCopied(true),
              () => setCopied(false),
            )
          }
        >
          {t('extensions.browser.copy')}
        </Button>
        <span role="status" className="text-small text-secondary">
          {isCopied && t('extensions.browser.copied')}
        </span>
      </div>
      <ul className="mt-2 divide-y border-t">
        {extensions.map(({ name, version, isOn }, index) => (
          <li key={index} className="flex items-baseline gap-3 py-2">
            <span className="min-w-0 flex-1 font-medium break-words">{name}</span>
            {isOn === false && (
              <span className="text-small text-secondary">{t('extensions.browser.off')}</span>
            )}
            <span className="text-secondary shrink-0 tabular-nums">{version}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
