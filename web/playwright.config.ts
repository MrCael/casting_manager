import { defineConfig, devices } from "@playwright/test";

const isCI = Boolean(process.env["CI"]);
const PORT = 4173;
// The trailing slash matters: page.goto("./") resolves against it
const BASE_URL = `http://localhost:${String(PORT)}/casting_manager/`;

export default defineConfig({
    testDir: "./e2e",
    forbidOnly: isCI,
    retries: isCI ? 1 : 0,
    reporter: isCI ? [["github"], ["html", { open: "never" }]] : "list",
    use: {
        baseURL: BASE_URL,
        trace: "retain-on-failure",
    },
    projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],

    // Test the production build, which is what gets deployed
    webServer: {
        command: `pnpm build && pnpm preview --port ${String(PORT)} --strictPort`,
        url: BASE_URL,
        reuseExistingServer: false,
        timeout: 120_000,
    },
});
