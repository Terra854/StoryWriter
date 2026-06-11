/**
 * Tests Context combination testing behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Context Combination Testing.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ContextCombinationTestingView } from './context-combination-testing';
import {
  contextCombinationCanRun,
  contextCombinationSummary,
} from './context-combination-testing.store';
import type {
  ContextCombinationTestingRequest,
  ContextCombinationTestingResult,
} from './context-combination-testing.types';

/**
 * Stores the request value used by the Context combination testing workflow.
 */
const request: ContextCombinationTestingRequest = {
  scenario_path: 'tests/fixtures/stress/context-combination-testing.scenario.json',
  output_dir: '/tmp/storywriter-us68',
  model_service_address: 'mock://context',
  combinations: [
    { name: 'Auto', mode: 'auto' },
    { name: 'Pinned', mode: 'pinned' },
  ],
  max_chapters: 1,
  max_words: 240,
};

/**
 * Stores the result value used by the Context combination testing workflow.
 */
const result: ContextCombinationTestingResult = {
  scenario_id: 'context-ui',
  status: 'completed',
  total_combinations: 2,
  completed_runs: 2,
  best_context_mode: 'auto',
  best_run_id: 'run-auto',
  best_quality_score: 3.8,
  report_path: '/tmp/storywriter-us68/reports/context-ui-context-combinations.json',
  warnings: [],
  runs: [
    {
      combination_name: 'Auto',
      context_mode: 'auto',
      run_id: 'run-auto',
      status: 'completed',
      quality_score: 3.8,
      continuity_issues_open: 0,
      word_count: 240,
      included_context: ['characters'],
      run_report_path: '/tmp/run-auto.json',
      evaluation_path: '/tmp/run-auto-eval.json',
      warnings: [],
    },
  ],
};

/**
 * Covers the behavior where the app summarizes context combination results and validates readiness.
 */
it('summarizes context combination results and validates readiness', () => {
  expect(contextCombinationCanRun(request)).toBe(true);
  expect(contextCombinationCanRun({ output_dir: '/tmp/storywriter-us68' })).toBe(false);
  expect(contextCombinationSummary(result)).toBe('completed · 2/2 combinations · best auto');
});

/**
 * Covers the behavior where the app renders context combination view and calls the injected runner.
 */
it('renders context combination view and calls the injected runner', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<ContextCombinationTestingView request={request} onRun={onRun} />);

  fireEvent.click(screen.getByRole('button', { name: 'Compare context' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('completed · 2/2 combinations · best auto')).toBeInTheDocument();
  expect(screen.getByText('Auto')).toBeInTheDocument();
});
