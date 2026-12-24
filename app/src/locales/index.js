/**
 * @file The texts of the app. Texts that name the bin exist once for each system, with the ending
 * `_windows` or `_macos`.
 */
import i18next from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';

/**
 * Loads the texts.
 *
 * @returns {Promise<unknown>} Resolves when they can be used.
 */
export function startTexts() {
  return i18next.use(initReactI18next).init({
    lng: 'en',
    fallbackLng: 'en',
    resources: { en: { translation: en } },
    interpolation: { escapeValue: false }, // React does this.
  });
}
