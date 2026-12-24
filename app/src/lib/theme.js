/** @file Puts light or dark on the page. */

const DARK = '(prefers-color-scheme: dark)';

/**
 * Uses a theme, and follows the system for as long as the choice is "system".
 *
 * @param {import('./schemas.js').Settings['theme']} choice What the user chose.
 * @returns {() => void} Stops following the system.
 */
export function applyTheme(choice) {
  const system = window.matchMedia(DARK);
  const apply = () => {
    const isDark = choice === 'dark' || (choice === 'system' && system.matches);
    document.documentElement.dataset.theme = isDark ? 'dark' : 'light';
  };
  apply();
  system.addEventListener('change', apply);
  return () => system.removeEventListener('change', apply);
}
