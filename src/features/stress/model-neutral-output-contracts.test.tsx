/**
 * Tests Model neutral output contracts behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Model Neutral Output Contracts.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ModelNeutralOutputContractsView } from './model-neutral-output-contracts';
import {
  contractCoversWorkflow,
  contractHasPromptCoverage,
  summarizeModelNeutralOutputContracts,
} from './model-neutral-output-contracts.store';
import type {
  ModelNeutralOutputContractListRequest,
  ModelNeutralOutputContractListResult,
  ModelNeutralOutputContractReport,
  ModelNeutralOutputContractSummary,
} from './model-neutral-output-contracts.types';

/**
 * Stores the contracts value used by the Model neutral output contracts workflow.
 */
const contracts: ModelNeutralOutputContractSummary[] = [
  {
    id: 'assistant-chat-response-v1',
    workflow: 'assistant_chat',
    title: 'Assistant chat response',
    required_fields: [
      'workflow',
      'status',
      'user_visible_text',
      'proposed_actions',
      'metadata',
      'warnings',
      'errors',
    ],
    proposed_action_types: ['request_context_documents', 'stage_manuscript_text'],
    recovery_strategy: 'Extract JSON, repair missing envelope fields, or return a safe error.',
    response_modes: ['control_json', 'broad_document_markdown'],
    prompt_template_ids: ['assistant-chat-v1'],
    examples: [],
  },
  {
    id: 'continuity-audit-response-v1',
    workflow: 'continuity_audit',
    title: 'Continuity audit response',
    required_fields: [
      'workflow',
      'status',
      'user_visible_text',
      'proposed_actions',
      'metadata',
      'warnings',
      'errors',
    ],
    proposed_action_types: ['request_context_documents', 'create_continuity_issue'],
    recovery_strategy: 'Extract JSON and keep findings reviewable.',
    response_modes: ['control_json'],
    prompt_template_ids: ['continuity-audit-v1'],
    examples: [],
  },
];

/**
 * Stores the report value used by the Model neutral output contracts workflow.
 */
const report: ModelNeutralOutputContractReport = {
  status: 'ready',
  contract_count: 2,
  workflow_count: 2,
  contracts,
  interpretations: [
    {
      label: 'strict assistant json',
      workflow: 'assistant_chat',
      contract_id: 'assistant-chat-response-v1',
      status: 'success',
      recovered: false,
      safe_failure: false,
      proposed_action_count: 0,
      metadata_keys: ['summary'],
      recovery_notes: [],
      user_visible_text: 'I can help.',
    },
  ],
  validation_issues: [],
  report_path: '/tmp/storywriter-us75/reports/model-neutral-output-contracts.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes model-neutral contracts and reports prompt coverage.
 */
it('summarizes model-neutral contracts and reports prompt coverage', () => {
  expect(contractCoversWorkflow(contracts, 'assistant_chat')).toBe(true);
  expect(contractCoversWorkflow(contracts, 'quality_evaluation')).toBe(false);
  expect(contractHasPromptCoverage(contracts[0])).toBe(true);
  expect(summarizeModelNeutralOutputContracts(contracts, report)).toMatchObject({
    statusLabel: 'ready',
    contractLabel: '2 contracts',
    workflowLabel: '2 workflows',
    interpretationLabel: '1 interpretation',
    reportLabel: '/tmp/storywriter-us75/reports/model-neutral-output-contracts.json',
  });
});

/**
 * Covers the behavior where the app renders an internal output-contract view and loads contracts through the injected
 * action.
 */
it('renders an internal output-contract view and loads contracts through the injected action', async () => {
  const request: ModelNeutralOutputContractListRequest = { workflow: 'assistant_chat' };
  const onLoad = vi
    .fn()
    .mockResolvedValue({ contracts } satisfies ModelNeutralOutputContractListResult);

  render(<ModelNeutralOutputContractsView request={request} onLoad={onLoad} />);

  expect(screen.getByRole('complementary', { name: 'Output contracts' })).toBeInTheDocument();
  expect(screen.getByText('0 contracts')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Load contracts' }));

  expect(onLoad).toHaveBeenCalledWith(request);
  expect(await screen.findByText('Assistant chat response')).toBeInTheDocument();
  expect(screen.getByText('control_json · broad_document_markdown · 1 prompt')).toBeInTheDocument();
});
