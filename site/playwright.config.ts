import { defineConfig } from "@playwright/test";

const baseURL = process.env.PLAYWRIGHT_BASE_URL ?? "http://127.0.0.1:4321";

export default defineConfig({
  testDir: "./tests",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  workers: 1,
  use: {
    baseURL,
    headless: true,
    channel: "chrome",
    viewport: { width: 1280, height: 900 },
  },
  webServer: {
    command: "bun run serve",
    port: 4321,
    reuseExistingServer: true,
    timeout: 20_000,
  },
});
