/**
 * Installs shared Vitest setup used by React component and integration tests. Keep global test
 * extensions here so individual specs stay focused on behavior.
 */
import '@testing-library/jest-dom';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

/**
 * Stores the Test Range value used by the Setup Tests workflow.
 */
const TestRange = globalThis.Range;

if (TestRange && !TestRange.prototype.getClientRects) {
  TestRange.prototype.getClientRects = () => [] as never;
}

if (TestRange && !TestRange.prototype.getBoundingClientRect) {
  TestRange.prototype.getBoundingClientRect = () =>
    ({
      x: 0,
      y: 0,
      width: 0,
      height: 0,
      top: 0,
      right: 0,
      bottom: 0,
      left: 0,
      toJSON: () => ({}),
    }) as never;
}

afterEach(() => {
  cleanup();
});
