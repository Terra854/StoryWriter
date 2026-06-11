/**
 * Tests Response recovery behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Response Recovery.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ResponseRecoveryView } from './response-recovery';
import { responseRecoverySummary } from './response-recovery.store';

/**
 * Covers the behavior where the app describes response recovery states.
 */
it('describes response recovery states', () => {
  expect(responseRecoverySummary()).toBe('Recovery enabled for malformed model responses');
  expect(
    responseRecoverySummary({
      recovered: true,
      safe_failure: false,
      recovery_notes: [],
      raw_response_preserved: true,
      response: {
        workflow: 'assistant_chat',
        status: 'success',
        user_visible_text: 'Answer',
        proposed_actions: [],
        metadata: {},
        warnings: [],
        errors: [],
      },
      contract: {
        id: 'assistant-chat-response-v1',
        workflow: 'assistant_chat',
        title: 'Assistant chat response',
        required_fields: [],
        proposed_action_types: [],
        recovery_strategy: 'repair',
      },
    }),
  ).toBe('Malformed response recovered into a structured envelope');

  render(<ResponseRecoveryView />);

  expect(screen.getByText('Response recovery')).toBeInTheDocument();
  expect(screen.getByText('Recovery enabled for malformed model responses')).toBeInTheDocument();
  expect(screen.getByText('safe failure')).toBeInTheDocument();
});
