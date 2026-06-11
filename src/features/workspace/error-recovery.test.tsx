/**
 * Tests Error recovery behavior for the workspace feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Error Recovery.
 */
import { expect, it } from 'vitest';

import { formatRecoverableError, recoverableErrorFromUnknown } from './error-recovery.store';

/**
 * Covers the behavior where the app keeps recovery guidance attached to user-facing errors.
 */
it('keeps recovery guidance attached to user-facing errors', () => {
  expect(
    formatRecoverableError({
      error: {
        code: 'project_missing',
        message: 'The selected project folder is missing.',
        recovery: ['Choose another project folder.', 'Remove it from Recent Projects.'],
      },
      fallbackMessage: 'Project could not be opened.',
    }),
  ).toBe(
    'The selected project folder is missing. Choose another project folder. Remove it from Recent Projects.',
  );
});

/**
 * Covers the behavior where the app normalizes plain thrown errors without dropping the fallback recovery.
 */
it('normalizes plain thrown errors without dropping the fallback recovery', () => {
  expect(
    recoverableErrorFromUnknown({
      error: new Error('Search index could not be read.'),
      fallbackMessage: 'Search failed.',
      fallbackRecovery: ['Save the document and try again.'],
    }),
  ).toEqual({
    code: 'Error',
    message: 'Search index could not be read.',
    recovery: ['Save the document and try again.'],
  });
});
