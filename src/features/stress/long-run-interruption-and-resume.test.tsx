/**
 * Tests Long run interruption and resume behavior for the stress feature. The cases describe
 * the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Long Run Interruption And Resume.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { LongRunResumeView } from './long-run-interruption-and-resume';
import {
  longRunResumeCanRun,
  longRunResumeSummary,
} from './long-run-interruption-and-resume.store';
import type {
  LongRunResumeRequest,
  LongRunResumeResult,
} from './long-run-interruption-and-resume.types';

/**
 * Stores the request value used by the Long run interruption and resume workflow.
 */
const request: LongRunResumeRequest = {
  run_report_path: '/tmp/storywriter-us79/reports/run-a-run.json',
};

/**
 * Stores the result value used by the Long run interruption and resume workflow.
 */
const result: LongRunResumeResult = {
  status: 'completed',
  run_id: 'run-a',
  resumed_from_step: 'compatibility_report',
  completed_steps: 8,
  total_steps: 8,
  run_report_path: '/tmp/storywriter-us79/reports/run-a-run.json',
  run: null,
  warnings: ['Run is already completed; no additional work was resumed.'],
};

/**
 * Covers the behavior where the app summarizes long-run resume checkpoints and validates readiness.
 */
it('summarizes long-run resume checkpoints and validates readiness', () => {
  expect(longRunResumeCanRun(request)).toBe(true);
  expect(longRunResumeCanRun({ output_dir: '/tmp/storywriter-us79' })).toBe(false);
  expect(longRunResumeSummary(result)).toBe('completed · 8/8 steps · compatibility_report');
});

/**
 * Covers the behavior where the app renders resume view and calls the injected resume action.
 */
it('renders resume view and calls the injected resume action', async () => {
  const onResume = vi.fn().mockResolvedValue(result);

  render(<LongRunResumeView request={request} onResume={onResume} />);

  fireEvent.click(screen.getByRole('button', { name: 'Resume run' }));

  expect(onResume).toHaveBeenCalledWith(request);
  expect(
    await screen.findByText('completed · 8/8 steps · compatibility_report'),
  ).toBeInTheDocument();
  expect(screen.getByText('/tmp/storywriter-us79/reports/run-a-run.json')).toBeInTheDocument();
});
