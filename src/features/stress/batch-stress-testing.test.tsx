/**
 * Tests Batch stress testing behavior for the stress feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Batch Stress Testing.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { BatchStressTestingView } from './batch-stress-testing';
import { batchStressCanRun, batchStressSummary } from './batch-stress-testing.store';
import type {
  BatchStressTestingRequest,
  BatchStressTestingResult,
} from './batch-stress-testing.types';

/**
 * Stores the request value used by the Batch stress testing workflow.
 */
const request: BatchStressTestingRequest = {
  suite: {
    suite_id: 'batch-ui',
    scenario_paths: ['tests/fixtures/stress/batch-stress-testing.scenario.json'],
    context_modes: ['auto', 'prioritized'],
    limits: { max_runs: 2, max_words_per_run: 240, max_chapters_per_run: 1 },
  },
  output_dir: '/tmp/storywriter-us78',
  model_service_address: 'mock://batch',
};

/**
 * Stores the result value used by the Batch stress testing workflow.
 */
const result: BatchStressTestingResult = {
  suite_id: 'batch-ui',
  status: 'completed',
  total_runs: 2,
  completed_runs: 2,
  aggregate_quality_score: 3.8,
  structured_response_success_rate: 1,
  report_path: '/tmp/storywriter-us78/reports/batch-ui-batch.json',
  warnings: [],
  runs: [
    {
      run_id: 'run-a',
      scenario_id: 'scenario-a',
      model_profile: 'Deterministic',
      context_mode: 'auto',
      status: 'completed',
      quality_score: 3.7,
      word_count: 240,
      structured_response_success_rate: 1,
      continuity_issues_open: 0,
      run_report_path: '/tmp/run-a.json',
      warnings: [],
    },
  ],
};

/**
 * Covers the behavior where the app summarizes batch stress results and validates readiness.
 */
it('summarizes batch stress results and validates readiness', () => {
  expect(batchStressCanRun(request)).toBe(true);
  expect(batchStressCanRun({ output_dir: '/tmp/storywriter-us78', suite: { suite_id: 'x' } })).toBe(
    false,
  );
  expect(batchStressSummary(result)).toBe('completed · 2/2 runs · score 3.8');
});

/**
 * Covers the behavior where the app renders batch stress view and calls the injected runner.
 */
it('renders batch stress view and calls the injected runner', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<BatchStressTestingView request={request} onRun={onRun} />);

  fireEvent.click(screen.getByRole('button', { name: 'Run batch' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('completed · 2/2 runs · score 3.8')).toBeInTheDocument();
  expect(screen.getByText('scenario-a')).toBeInTheDocument();
});
