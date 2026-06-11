/**
 * Tests Structured responses behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Structured Responses.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StructuredResponsesView } from './structured-responses';
import {
  BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS,
  STRUCTURED_RESPONSE_REQUIRED_FIELDS,
  structuredResponseSummary,
} from './structured-responses.store';

/**
 * Covers the behavior where the app summarizes structured response contracts and required fields.
 */
it('summarizes structured response contracts and required fields', () => {
  expect(STRUCTURED_RESPONSE_REQUIRED_FIELDS).toContain('proposed_actions');
  expect(structuredResponseSummary(BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS)).toBe(
    '9 structured response contracts',
  );

  render(<StructuredResponsesView />);

  expect(screen.getByText('Structured responses')).toBeInTheDocument();
  expect(screen.getByText('9 structured response contracts')).toBeInTheDocument();
  expect(screen.getByText('actions')).toBeInTheDocument();
});
