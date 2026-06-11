/**
 * Tests External agent test entry points behavior for the stress feature. The cases describe
 * the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for External Agent Test Entry Points.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ExternalAgentHarnessView } from './external-agent-entry-points';
import {
  externalAgentHarnessCanRun,
  externalAgentHarnessDisabledReason,
  summarizeExternalAgentHarnessResult,
} from './external-agent-entry-points.store';
import type {
  ExternalAgentHarnessRequest,
  ExternalAgentHarnessResult,
} from './external-agent-entry-points.types';

/**
 * Stores the request value used by the External agent test entry points workflow.
 */
const request: ExternalAgentHarnessRequest = {
  scenario_path: 'tests/fixtures/stress/external-agent-test-entry-points.scenario.json',
  output_dir: '/tmp/storywriter-us70',
  model_service_address: 'mock://external-agent',
  max_chapters: 2,
  max_words: 320,
};

/**
 * Stores the result value used by the External agent test entry points workflow.
 */
const result: ExternalAgentHarnessResult = {
  run_id: 'run-70',
  status: 'completed',
  project_path: '/tmp/storywriter-us70/fixtures/project',
  trace_path: '/tmp/storywriter-us70/runs/run-70/trace.jsonl',
  report_path: '/tmp/storywriter-us70/reports/run-70-external-agent.json',
  created: {
    category_ids: ['category-character'],
    entry_ids: ['entry-iris'],
    story_ids: ['story-glass-tide'],
    document_ids: ['chapter-1', 'ledger-tide'],
  },
  workflow_results: [
    {
      workflow: 'long_form_generation',
      status: 'completed',
      artifact_path: '/tmp/storywriter-us70/long-form/reports/run.json',
      summary: '2 chapters, 340 words, 2 quality findings',
    },
  ],
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes external agent results and validates run readiness.
 */
it('summarizes external agent results and validates run readiness', () => {
  expect(externalAgentHarnessCanRun(request)).toBe(true);
  expect(externalAgentHarnessDisabledReason(request)).toBeNull();
  expect(externalAgentHarnessCanRun({ output_dir: '/tmp/storywriter-us70' })).toBe(false);
  expect(summarizeExternalAgentHarnessResult(result)).toMatchObject({
    statusLabel: 'completed',
    projectLabel: '2 documents · 1 world entries',
    workflowLabel: '1 workflow collected',
  });
});

/**
 * Covers the behavior where the app renders an internal external-agent harness view and runs the injected backend
 * action.
 */
it('renders an internal external-agent harness view and runs the injected backend action', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<ExternalAgentHarnessView request={request} onRun={onRun} />);

  expect(screen.getByRole('complementary', { name: 'External agent harness' })).toBeInTheDocument();
  expect(screen.getByText('No run loaded')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Run harness' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('long_form_generation')).toBeInTheDocument();
  expect(
    screen.getByText('/tmp/storywriter-us70/reports/run-70-external-agent.json'),
  ).toBeInTheDocument();
});
