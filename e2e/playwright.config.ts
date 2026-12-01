import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

// Build the site first (trunk build --release). wrangler dev then serves it exactly as
// production does: static files first, and /api/* through the Worker when crates/api exists.
const port = 8788;
const hasWorkerConfig = existsSync("../wrangler.toml");

export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  reporter: process.env.CI ? [["github"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: `http://127.0.0.1:${port}`,
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: hasWorkerConfig
      ? `npx wrangler dev --cwd .. --port ${port} --ip 127.0.0.1`
      : `npx wrangler dev --assets ../crates/web/dist --port ${port} --ip 127.0.0.1`,
    url: `http://127.0.0.1:${port}/`,
    // The first run compiles the API Worker.
    timeout: 300_000,
    reuseExistingServer: !process.env.CI,
  },
});
