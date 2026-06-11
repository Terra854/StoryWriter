/**
 * Tests Quality regression tracking behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Quality Regression Tracking.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { QualityRegressionTrackingView } from './quality-regression-tracking';
import {
  qualityRegressionCanRun,
  qualityRegressionSummary,
} from './quality-regression-tracking.store';
import type {
  QualityRegressionTrackingRequest,
  QualityRegressionTrackingResult,
} from './quality-regression-tracking.types';

/**
 * Stores the request value used by the Quality regression tracking workflow.
 */
const request: QualityRegressionTrackingRequest = {
  baseline_run_report_path: '/tmp/baseline.json',
  candidate_run_report_path: '/tmp/candidate.json',
  output_dir: '/tmp/storywriter-us80',
};

/**
 * Stores the result value used by the Quality regression tracking workflow.
 */
const result: QualityRegressionTrackingResult = {
  status: 'regressed',
  baseline_run_id: 'baseline',
  candidate_run_id: 'candidate',
  quality_score_delta: -0.6,
  continuity_delta: 2,
  format_reliability_delta: 0,
  regressions: [
    {
      dimension: 'continuity',
      severity: 'High',
      message: 'Candidate introduced 2 additional continuity issue(s).',
    },
  ],
  summary: 'Candidate has high-severity regressions.',
  report_path: '/tmp/storywriter-us80/reports/baseline-vs-candidate-quality-regression.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes quality regression comparisons and validates readiness.
 */
it('summarizes quality regression comparisons and validates readiness', () => {
  expect(qualityRegressionCanRun(request)).toBe(true);
  expect(qualityRegressionCanRun({ baseline_run_report_path: '/tmp/baseline.json' })).toBe(false);
  expect(qualityRegressionSummary(result)).toBe('regressed · quality -0.6 · continuity 2');
});

/**
 * Covers the behavior where the app renders regression tracking view and calls the injected comparison.
 */
it('renders regression tracking view and calls the injected comparison', async () => {
  const onCompare = vi.fn().mockResolvedValue(result);

  render(<QualityRegressionTrackingView request={request} onCompare={onCompare} />);

  fireEvent.click(screen.getByRole('button', { name: 'Compare runs' }));

  expect(onCompare).toHaveBeenCalledWith(request);
  expect(await screen.findByText('regressed · quality -0.6 · continuity 2')).toBeInTheDocument();
  expect(
    screen.getByText('Candidate introduced 2 additional continuity issue(s).'),
  ).toBeInTheDocument();
});
