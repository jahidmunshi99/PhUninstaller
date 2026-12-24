/** @file Tests for sizes. */
import { expect, test } from 'vitest';
import { addSizes, formatDay, formatSize } from './format.js';

/**
 * @param {number} bytes Bytes.
 * @returns {import('./format.js').Size} The size.
 */
const known = (bytes) => ({ kind: 'known', bytes });

test('sizes follow the file manager of the system', () => {
  expect(formatSize(known(0), 'windows')).toBe('0 B');
  expect(formatSize(known(1536), 'windows')).toBe('1.5 KB');
  expect(formatSize(known(210 * 1024 ** 2), 'windows')).toBe('210 MB');
  expect(formatSize(known(210_000_000), 'macos')).toBe('210 MB');
  expect(formatSize(known(1024 ** 2 - 1), 'windows')).toBe('1 MB');
});

test('an unknown size is never shown as zero', () => {
  expect(formatSize({ kind: 'unknown' }, 'windows')).toBe('Unknown');
  expect(formatSize({ kind: 'partial', bytes: 1024 }, 'windows')).toBe('about 1 KB');
  expect(formatDay(null)).toBe('Unknown');
});

test('a sum with unknown parts is not exact', () => {
  expect(addSizes([known(1), known(2)])).toEqual(known(3));
  expect(addSizes([known(1), { kind: 'unknown' }])).toEqual({ kind: 'partial', bytes: 1 });
  expect(addSizes([{ kind: 'unknown' }])).toEqual({ kind: 'unknown' });
  expect(addSizes([])).toEqual(known(0));
});
