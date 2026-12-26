/** @file Checks the contrast of the colour pairs that the app uses, in light and dark. */
import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';

const css = readFileSync('src/styles/tokens.css', 'utf8');

/**
 * Reads the colours of one theme.
 *
 * @param {string} selector Start of its block.
 * @returns {Record<string, string>} Colour by name.
 */
function read(selector) {
  const block = css.slice(css.indexOf(`${selector} {`)).split('}')[0] ?? '';
  return Object.fromEntries(
    [...block.matchAll(/--([\w-]+): (#\w{6})/g)].map((match) => [match[1], match[2]]),
  );
}

/**
 * How bright a colour is, as WCAG defines it.
 *
 * @param {string} color Colour as #rrggbb.
 * @returns {number} From 0 to 1.
 */
function luminance(color) {
  const [red = 0, green = 0, blue = 0] = [1, 3, 5]
    .map((start) => parseInt(color.slice(start, start + 2), 16) / 255)
    .map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/**
 * The contrast between two colours.
 *
 * @param {string} one A colour.
 * @param {string} other Another colour.
 * @returns {number} From 1 to 21.
 */
function contrast(one, other) {
  const [dark = 0, light = 0] = [luminance(one), luminance(other)].sort((a, b) => a - b);
  return (light + 0.05) / (dark + 0.05);
}

const surfaces = ['surface-chrome', 'surface-pane', 'surface-panel', 'surface-hover'];
const signs = [
  'text-primary',
  'text-secondary',
  'accent-base',
  'danger-base',
  'warning-base',
  'success-base',
];
const pairs = [
  ...signs.flatMap((sign) => surfaces.map((surface) => [sign, surface, 4.5])),
  ['text-on-accent', 'accent-base', 4.5],
  ['text-primary', 'accent-soft', 4.5],
  ['text-secondary', 'accent-soft', 4.5],
  ['accent-base', 'accent-soft', 4.5],
  ['warning-base', 'warning-soft', 4.5],
  ['text-primary', 'warning-soft', 4.5],
  ['brand-text', 'brand-top', 4.5],
  ['brand-text', 'brand-middle', 4.5],
  ['brand-text', 'brand-bottom', 4.5],
  ['brand-active-text', 'brand-active', 4.5],
  ['line-control', 'surface-panel', 3],
  ['line-control', 'surface-pane', 3],
  ['line-control', 'surface-chrome', 3],
];

test.each([':root', ":root[data-theme='dark']"])('%s has enough contrast', (selector) => {
  const colors = read(selector);
  const weak = pairs
    .map(([one, other, wanted]) => ({
      pair: `${one} on ${other}`,
      wanted: Number(wanted),
      found: contrast(colors[String(one)] ?? '', colors[String(other)] ?? ''),
    }))
    .filter(({ wanted, found }) => !(found >= wanted));
  expect(weak).toEqual([]);
});
