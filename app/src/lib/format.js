/** @file Sizes and dates as text. */
import i18next from 'i18next';

/**
 * A size. `partial` means that some folders could not be read, `unknown` that none could.
 *
 * @typedef {{ kind: 'known' | 'partial', bytes: number } | { kind: 'unknown' }} Size
 */

const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];

/**
 * Writes a size the way the file manager of the system does: Windows counts in steps of 1024,
 * macOS and Linux in steps of 1000.
 *
 * @param {Size} size The size.
 * @param {import('./schemas.js').Platform} platform The system.
 * @returns {string} For example "210 MB", "about 210 MB" or "Unknown".
 */
export function formatSize(size, platform) {
  if (size.kind === 'unknown') return i18next.t('size.unknown');
  const step = platform === 'windows' ? 1024 : 1000;
  let value = size.bytes;
  let unit = 0;
  // Compared after rounding, so that 1023.9 KB becomes 1 MB and not 1,024 KB.
  while (unit < UNITS.length - 1 && round(value) >= step) {
    value /= step;
    unit += 1;
  }
  const text = `${round(value).toLocaleString('en')} ${UNITS[unit]}`;
  return size.kind === 'partial' ? i18next.t('size.partial', { size: text }) : text;
}

/**
 * One digit after the point for small numbers, none for others.
 *
 * @param {number} value The number.
 * @returns {number} The rounded number.
 */
function round(value) {
  return value < 10 ? Math.round(value * 10) / 10 : Math.round(value);
}

/**
 * Adds sizes. If one is not fully known, neither is the sum.
 *
 * @param {Size[]} sizes The sizes.
 * @returns {Size} The sum.
 */
export function addSizes(sizes) {
  const readable = sizes.flatMap((size) => (size.kind === 'unknown' ? [] : [size]));
  if (sizes.length > 0 && readable.length === 0) return { kind: 'unknown' };
  const bytes = readable.reduce((sum, size) => sum + size.bytes, 0);
  const complete = sizes.every((size) => size.kind === 'known');
  return { kind: complete ? 'known' : 'partial', bytes };
}

/**
 * Writes a day.
 *
 * @param {string | null} date ISO date, or null if the system did not record it.
 * @returns {string} For example "24 Dec 2026" or "Unknown".
 */
export function formatDay(date) {
  if (!date) return i18next.t('date.unknown');
  // A day without a time is read as UTC, so it must be written as UTC to stay the same day.
  return new Date(date).toLocaleDateString('en-GB', { dateStyle: 'medium', timeZone: 'UTC' });
}

/**
 * Writes a day and a time.
 *
 * @param {string} date ISO date and time.
 * @returns {string} For example "24 Dec 2026, 14:30".
 */
export function formatMoment(date) {
  return new Date(date).toLocaleString('en-GB', { dateStyle: 'medium', timeStyle: 'short' });
}
