import base from "/tmp/w/mg/c/app/playwright.config.js";
export default { ...base, testDir: "/tmp/w/mg/c/app/tests", globalSetup: "/tmp/w/mg/c/app/tests/warm-up.js", workers: 3, use: { ...base.use, launchOptions: { executablePath: "/opt/pw-browsers/chromium_headless_shell-1243/chrome-headless-shell-linux64/chrome-headless-shell" } } };
