/**
 * Tests Tool action parsing behavior for the stress feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Tool Action Parsing.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ToolActionParsingView } from './tool-action-parsing';
import { actionStatusCounts, summarizeToolActionParsing } from './tool-action-parsing.store';
import type {
  ToolActionParseRequest,
  ToolActionParseResult,
  ToolActionParsingReport,
} from './tool-action-parsing.types';

/**
 * Stores the result value used by the Tool action parsing workflow.
 */
const result: ToolActionParseResult = {
  workflow: 'assistant_chat',
  contract_id: 'assistant-chat-response-v1',
  status: 'ready',
  user_visible_text: 'I staged a revision.',
  recovered: false,
  safe_failure: false,
  action_count: 1,
  valid_action_count: 1,
  invalid_action_count: 0,
  unsupported_action_count: 0,
  actions: [
    {
      index: 0,
      action_type: 'stage_manuscript_text',
      source_action_type: 'stage_document_text',
      status: 'valid',
      review_required: true,
      payload: { replacement_text: 'new' },
      raw_action: null,
      warnings: ['Normalized action type.'],
      errors: [],
    },
  ],
  warnings: ['Normalized action type.'],
  recovery_notes: [],
  errors: [],
};

/**
 * Stores the report value used by the Tool action parsing workflow.
 */
const report: ToolActionParsingReport = {
  status: 'ready',
  sample_count: 1,
  parsed_samples: [result],
  validation_issues: [],
  report_path: '/tmp/storywriter-us76/reports/tool-action-parsing.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes parsed action state for the internal harness.
 */
it('summarizes parsed action state for the internal harness', () => {
  expect(actionStatusCounts(result.actions)).toEqual({ valid: 1 });
  expect(summarizeToolActionParsing(result, report)).toMatchObject({
    statusLabel: 'ready',
    actionLabel: '1 action',
    validLabel: '1 valid',
    reviewLabel: '1 reviewable',
    reportLabel: '/tmp/storywriter-us76/reports/tool-action-parsing.json',
  });
});

/**
 * Covers the behavior where the app renders an internal parser view and loads results through the injected action.
 */
it('renders an internal parser view and loads results through the injected action', async () => {
  const request: ToolActionParseRequest = {
    workflow: 'assistant_chat',
    raw_response: '{}',
    include_raw_actions: false,
  };
  const onParse = vi.fn().mockResolvedValue(result);

  render(<ToolActionParsingView request={request} onParse={onParse} />);

  expect(screen.getByRole('complementary', { name: 'Tool action parsing' })).toBeInTheDocument();
  expect(screen.getByText('0 actions')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Parse actions' }));

  expect(onParse).toHaveBeenCalledWith(request);
  expect(await screen.findByText('stage_manuscript_text')).toBeInTheDocument();
  expect(
    screen.getByText('source stage_document_text · 0 errors · 1 warnings'),
  ).toBeInTheDocument();
});
