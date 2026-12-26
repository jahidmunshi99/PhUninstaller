/** @file Tests for the bundles of messages. */
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { bundle } from './job.js';

/** @type {(checked: number) => import('./schemas.js').JobEvent} */
const progress = (checked) => ({ type: 'progress', checked });

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

test('many messages are shown together and in order', () => {
  const show = vi.fn();
  const { receive } = bundle(show);
  for (let number = 0; number < 1000; number += 1) receive(progress(number));
  vi.runAllTimers();
  receive(progress(1000));
  vi.runAllTimers();
  expect(show).toHaveBeenCalledTimes(2);
  expect(show.mock.calls.flat(2)).toEqual(Array.from({ length: 1001 }, (_, it) => progress(it)));
});

test('nothing is shown after leaving', () => {
  const show = vi.fn();
  const { receive, leave } = bundle(show);
  receive(progress(1));
  leave();
  receive(progress(2));
  vi.runAllTimers();
  expect(show).not.toHaveBeenCalled();
});
