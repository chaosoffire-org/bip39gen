import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  workers: 1,
  use: {
    baseURL: "http://127.0.0.1:4321",
    headless: true,
    channel: 'chrome',
    viewport: { width: 1280, height: 900 },
  },
  webServer: {
    command: "npm run serve",
    port: 4321,
    reuseExistingServer: true,
    timeout: 20_000,
  },
});
