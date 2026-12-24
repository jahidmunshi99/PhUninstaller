/** @file Runs before every test file: texts, matchers and what jsdom lacks. */
import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';
import { startTexts } from '../src/locales/index.js';

await startTexts();
afterEach(cleanup);

vi.stubGlobal('matchMedia', () => ({
  matches: false,
  addEventListener: () => {},
  removeEventListener: () => {},
}));
