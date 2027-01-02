import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  // Ở CI, một `test.only` bị sót phải làm lượt chạy đỏ.
  forbidOnly: Boolean(process.env.CI),
  globalSetup: "./tests/warm-up.js",
  outputDir: "./node_modules/.cache/playwright",
  use: { baseURL: "http://127.0.0.1:1420" },
  webServer: {
    command: "pnpm run dev",
    url: "http://127.0.0.1:1420",
  },
});
