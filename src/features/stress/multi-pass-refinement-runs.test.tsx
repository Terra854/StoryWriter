/**
 * Tests Multi pass refinement runs behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Multi Pass Refinement Runs.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { MultiPassRefinementRunsView } from './multi-pass-refinement-runs';
import {
  multiPassRefinementCanRun,
  multiPassRefinementSummary,
} from './multi-pass-refinement-runs.store';
import type {
  MultiPassRefinementRequest,
  MultiPassRefinementResult,
} from './multi-pass-refinement-runs.types';

/**
 * Stores the request value used by the Multi pass refinement runs workflow.
 */
const request: MultiPassRefinementRequest = {
  scenario_path: 'tests/fixtures/stress/multi-pass-refinement-runs.scenario.json',
  output_dir: '/tmp/storywriter-us73',
  model_service_address: 'mock://refine',
  max_passes: 2,
  min_quality_delta: 0.1,
  max_chapters: 1,
  max_words: 240,
};

/**
 * Stores the result value used by the Multi pass refinement runs workflow.
 */
const result: MultiPassRefinementResult = {
  scenario_id: 'refine-ui',
  status: 'completed',
  total_passes: 2,
  completed_passes: 2,
  baseline_run_id: 'run-base',
  final_run_id: 'run-final',
  baseline_quality_score: 3.2,
  final_quality_score: 3.6,
  quality_delta: 0.4,
  report_path: '/tmp/storywriter-us73/reports/refine-ui-multi-pass-refinement.json',
  warnings: [],
  adjustments: [
    {
      pass_number: 2,
      changed_dimension: 'prose_quality',
      previous_strategy: 'baseline premise',
      new_strategy: 'concrete action',
      reason: 'Improve thin prose.',
    },
  ],
  passes: [
    {
      pass_number: 1,
      run_id: 'run-base',
      status: 'completed',
      route_label: 'baseline',
      quality_score: 3.2,
      continuity_issues_open: 1,
      run_report_path: '/tmp/run-base.json',
      adjustments_applied: [],
    },
    {
      pass_number: 2,
      run_id: 'run-final',
      status: 'completed',
      route_label: 'refined',
      quality_score: 3.6,
      continuity_issues_open: 0,
      run_report_path: '/tmp/run-final.json',
      adjustments_applied: [
        {
          pass_number: 2,
          changed_dimension: 'prose_quality',
          previous_strategy: 'baseline premise',
          new_strategy: 'concrete action',
          reason: 'Improve thin prose.',
        },
      ],
    },
  ],
};

/**
 * Covers the behavior where the app summarizes multi-pass refinement results and validates readiness.
 */
it('summarizes multi-pass refinement results and validates readiness', () => {
  expect(multiPassRefinementCanRun(request)).toBe(true);
  expect(multiPassRefinementCanRun({ output_dir: '/tmp/storywriter-us73' })).toBe(false);
  expect(multiPassRefinementSummary(result)).toBe('completed · 2/2 passes · delta 0.4');
});

/**
 * Covers the behavior where the app renders multi-pass refinement view and calls the injected runner.
 */
it('renders multi-pass refinement view and calls the injected runner', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<MultiPassRefinementRunsView request={request} onRun={onRun} />);

  fireEvent.click(screen.getByRole('button', { name: 'Run refinement' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('completed · 2/2 passes · delta 0.4')).toBeInTheDocument();
  expect(screen.getByText('Pass 2')).toBeInTheDocument();
});
