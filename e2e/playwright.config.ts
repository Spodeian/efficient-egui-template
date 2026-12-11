import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

// Build the site first (trunk build --release). wrangler dev then serves it exactly as
// production does: static files first, and /api/* through the Worker when crates/api exists.
// tools/local-ci.sh gives each run on this machine its own port, so that a run never tests a
// server another one started.
const port = Number(process.env.E2E_PORT ?? 8788);
const checking = !!(process.env.CI || process.env.E2E_PORT);
const hasWorkerConfig = existsSync("../wrangler.toml");

export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  // One browser at a time: several software-rendered egui canvases starve each other and time out.
  workers: 1,
  forbidOnly: checking,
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
    reuseExistingServer: !checking,
  },
});
