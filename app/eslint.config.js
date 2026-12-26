/**
 * @file Lint rules. Besides the usual checks they enforce three project rules: every file has a
 * header, exported functions are documented, and interface text lives in the language files.
 */
import js from '@eslint/js';
import jsdoc from 'eslint-plugin-jsdoc';
import reactHooks from 'eslint-plugin-react-hooks';
import { defineConfig, globalIgnores } from 'eslint/config';
import globals from 'globals';

export default defineConfig([
  globalIgnores([
    'dist/',
    'dist-designs/',
    'coverage/',
    'src-tauri/',
    'test-results/',
    'playwright-report/',
  ]),
  js.configs.recommended,
  {
    files: ['**/*.{js,jsx}'],
    plugins: { jsdoc },
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: 'module',
      parserOptions: { ecmaFeatures: { jsx: true } },
    },
    settings: { jsdoc: { mode: 'typescript' } },
    rules: {
      eqeqeq: 'error',
      'no-console': 'error',
      'jsdoc/require-file-overview': 'error',
      'jsdoc/require-jsdoc': [
        'error',
        { publicOnly: true, require: { ArrowFunctionExpression: true, FunctionExpression: true } },
      ],
      'jsdoc/require-param': 'error',
      'jsdoc/require-param-type': 'error',
      'jsdoc/require-returns': 'error',
      'jsdoc/check-param-names': 'error',
    },
  },
  {
    files: ['src/**/*.{js,jsx}'],
    extends: [reactHooks.configs.flat.recommended],
    languageOptions: { globals: globals.browser },
    rules: {
      'no-restricted-syntax': [
        'error',
        {
          selector: 'JSXText[value=/\\p{L}/u]',
          message: 'Put interface text in src/locales/ and show it with t().',
        },
        {
          selector:
            'JSXAttribute[name.name=/^(aria-label|title|placeholder|alt|label|description)$/] > Literal[value=/\\p{L}/u]',
          message: 'Put interface text in src/locales/ and show it with t().',
        },
      ],
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              group: ['@tauri-apps/*'],
              message: 'Only src/lib/ipc.js may talk to the engine.',
            },
          ],
        },
      ],
    },
  },
  {
    files: ['src/lib/ipc.js'],
    rules: { 'no-restricted-imports': 'off' },
  },
  {
    files: ['**/*.test.{js,jsx}'],
    rules: { 'no-restricted-syntax': 'off', 'no-restricted-imports': 'off' },
  },
  {
    files: ['*.config.js', 'scripts/**', 'tests/**', 'designs/**'],
    languageOptions: { globals: { ...globals.node, ...globals.browser } },
    rules: { 'no-console': 'off' },
  },
]);
