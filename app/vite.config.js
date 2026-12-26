/**
 * @file Vite and Vitest settings. Tauri loads the dev server on a fixed port and the built files
 * from `dist/`.
 */
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 1430,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    // The oldest web views we support: Safari 18 on macOS 15 and the WebView2 that updates itself.
    target: ['safari18', 'chrome130'],
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.{js,jsx}', 'designs/**/*.test.jsx'],
    setupFiles: ['tests/setup.js'],
    restoreMocks: true,
  },
});
