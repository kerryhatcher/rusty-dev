import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: './tests',
  use: { baseURL: 'http://127.0.0.1:4190', headless: true },
  webServer: { command: 'bun scripts/static-server.mjs', url: 'http://127.0.0.1:4190/rusty-dev/', reuseExistingServer: false },
});
