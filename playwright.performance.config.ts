/** Opt-in, single-worker measurements against the production frontend and an offline bridge. */
import { defineConfig } from '@playwright/test';
import base from './playwright.config';

const url = 'http://127.0.0.1:14345';
export default defineConfig({
  ...base,
  projects: base.projects?.filter((p) => p.name === 'desktop-chromium'),
  workers: 1,
  fullyParallel: false,
  retries: 0,
  repeatEach: 3,
  timeout: 120_000,
  reporter: 'list',
  // The scheduling matrix records Chromium traces separately from normal timing runs.
  grep: process.env.STORYWRITER_EDITOR_SCHEDULING ? /editor scheduling/ : /editor benchmark/,
  metadata: { editorBenchmark: true },
  use: { ...base.use, baseURL: url },
  webServer: {
    command: 'npm run preview -- --host 127.0.0.1 --port 14345 --strictPort',
    url,
    reuseExistingServer: false,
  },
});
