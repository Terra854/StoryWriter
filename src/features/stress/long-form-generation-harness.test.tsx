/**
 * Tests Long form generation harness behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Long Form Generation Harness.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { LongFormGenerationHarnessView } from './long-form-generation';
import {
  longFormHarnessCanRun,
  longFormHarnessDisabledReason,
  summarizeLongFormHarnessResult,
} from './long-form-generation.store';
import type {
  LongFormGenerationRequest,
  LongFormGenerationResult,
} from './long-form-generation.types';

/**
 * Stores the request value used by the Long form generation harness workflow.
 */
const request: LongFormGenerationRequest = {
  scenario_path: 'tests/fixtures/stress/long-form-generation-harness.scenario.json',
  output_dir: '/tmp/storywriter-us69',
  model_service_address: 'mock://deterministic',
  max_chapters: 2,
  max_words: 360,
};

/**
 * Stores the result value used by the Long form generation harness workflow.
 */
const result: LongFormGenerationResult = {
  run_id: 'run-1',
  status: 'completed',
  project_path: '/tmp/storywriter-us69/fixtures/project',
  outputs: {
    manuscript_paths: ['stories/story-main/manuscript/chapter-1.md'],
    trace_path: '/tmp/storywriter-us69/runs/run-1/trace.jsonl',
    evaluation_path: '/tmp/storywriter-us69/evaluations/run-1.json',
    compatibility_report_path: '/tmp/storywriter-us69/reports/run-1-compatibility.json',
    run_report_path: '/tmp/storywriter-us69/reports/run-1-run.json',
  },
  summary: {
    word_count: 420,
    chapters: 2,
    structured_response_success_rate: 1,
    quality_score: 4.2,
    continuity_issues_open: 1,
  },
  run_status: {
    run_id: 'run-1',
    status: 'completed',
    current_step: 'compatibility_report',
    completed_steps: 8,
    total_steps: 8,
    current_document_id: 'chapter-2',
    word_count_generated: 420,
    last_trace_id: 'compatibility_report',
    can_resume: true,
  },
  steps: [],
  context_choices: [
    {
      step_id: 'draft_chapter_01',
      document_id: 'chapter-1',
      context_mode: 'automatic',
      included: ['characters'],
      reason: 'Automatic context selected.',
    },
  ],
  quality_findings: [
    {
      id: 'continuity-1',
      severity: 'High',
      category: 'continuity',
      message: 'Intentional fixture contradiction reserved for audit calibration.',
      document_id: 'chapter-1',
    },
  ],
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes long-form harness results and validates run readiness.
 */
it('summarizes long-form harness results and validates run readiness', () => {
  expect(longFormHarnessCanRun(request)).toBe(true);
  expect(longFormHarnessDisabledReason(request)).toBeNull();
  expect(longFormHarnessCanRun({ output_dir: '/tmp/storywriter-us69' })).toBe(false);
  expect(summarizeLongFormHarnessResult(result)).toMatchObject({
    statusLabel: 'completed · 8/8 steps',
    artifactLabel: '2 chapters · 420 words',
    contextLabel: '1 context choice traced',
  });
});

/**
 * Covers the behavior where the app renders a long-form harness view and runs through the injected backend action.
 */
it('renders a long-form harness view and runs through the injected backend action', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<LongFormGenerationHarnessView request={request} onRun={onRun} />);

  expect(
    screen.getByRole('complementary', { name: 'Long-form generation harness' }),
  ).toBeInTheDocument();
  expect(screen.getByText('No run loaded')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Run harness' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('completed · 8/8 steps')).toBeInTheDocument();
  expect(screen.getByText('/tmp/storywriter-us69/reports/run-1-run.json')).toBeInTheDocument();
});
