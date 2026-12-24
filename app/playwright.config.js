/**
 * @file Settings for the interface tests in a real browser. They run the built interface with a
 * stand-in for the engine; the engine has its own tests in Rust.
 */
import { defineConfig, devices } from '@playwright/test';

// Only needed where Playwright's own browser cannot be downloaded.
const launchOptions = { executablePath: process.env.PH_CHROMIUM_PATH || undefined };

export default defineConfig({
  testDir: 'tests/e2e',
  forbidOnly: Boolean(process.env.CI),
  reporter: 'list',
  // Windows shows the interface in Chromium (WebView2), macOS in WebKit.
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'], launchOptions } },
    { name: 'webkit', use: devices['Desktop Safari'] },
  ],
  webServer: [
    {
      command: 'pnpm build && pnpm preview --port 4173 --strictPort',
      url: 'http://localhost:4173',
      reuseExistingServer: !process.env.CI,
    },
    {
      command: 'pnpm dev',
      url: 'http://localhost:1430/designs/',
      reuseExistingServer: !process.env.CI,
    },
  ],
});
