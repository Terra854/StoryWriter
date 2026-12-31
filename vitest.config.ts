/**
 * Configures the Vitest environment used by unit and React integration tests.
 */
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

/**
 * Exports the Vitest configuration that decides which files run in the jsdom test environment.
 */
export default defineConfig({
  plugins: [react()],
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/setupTests.ts'],
    globals: true,
    // The harness selection guard runs under node:test in the release and harness scripts.
    // The release harness runs these Node test modules with node --test.
    exclude: [
      '**/node_modules/**',
      '**/dist/**',
      '**/tests/e2e/**',
      'scripts/desktop-release.test.mjs',
      'scripts/test-harness.test.mjs',
      'scripts/local-model.test.mjs',
      'scripts/install-semantic-model.test.mjs',
    ],
  },
});
