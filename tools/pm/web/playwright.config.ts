import { defineConfig } from "@playwright/test";

// Real drags in a real browser, on trial data in memory. Only this port: a click on the real service would be an act of the user.
const port = 8797;

export default defineConfig({
  testDir: "e2e",
  workers: 1,
  outputDir: "node_modules/.e2e",
  use: { baseURL: `http://127.0.0.1:${port}`, launchOptions: { executablePath: "/opt/google/chrome/chrome" }, viewport: { width: 1440, height: 1000 }, actionTimeout: 5000 },
  webServer: { command: `python3 -B dev/trial.py --port ${port}`, port, reuseExistingServer: false },
});
