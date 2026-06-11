/**
 * Tests Profile routed decomposition behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Profile Routed Decomposition.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { LongFormGenerationHarnessView } from './long-form-generation';
import { summarizeLongFormHarnessResult } from './long-form-generation.store';
import type { LongFormGenerationResult } from './long-form-generation.types';
import { StoryQualityEvaluationView } from './story-quality-evaluation';
import { summarizeStoryQualityResult } from './story-quality-evaluation.store';
import type { StoryQualityEvaluationResult } from './story-quality-evaluation.types';

/**
 * Stores the long Form Result value used by the Profile routed decomposition workflow.
 */
const longFormResult: LongFormGenerationResult = {
  run_id: 'route-run',
  status: 'completed',
  route_mode: 'decomposed',
  route_reason: 'Model profile enables large-task decomposition for long_form_generation.',
  project_path: '/tmp/storywriter-us84/fixtures/project',
  outputs: {
    manuscript_paths: ['stories/story-main/manuscript/chapter-1.md'],
    trace_path: '/tmp/storywriter-us84/runs/route-run/trace.jsonl',
    evaluation_path: '/tmp/storywriter-us84/evaluations/route-run.json',
    compatibility_report_path: '/tmp/storywriter-us84/reports/route-run-compatibility.json',
    run_report_path: '/tmp/storywriter-us84/reports/route-run-run.json',
  },
  summary: {
    word_count: 900,
    chapters: 2,
    structured_response_success_rate: 1,
    quality_score: 4.1,
    continuity_issues_open: 0,
  },
  run_status: {
    run_id: 'route-run',
    status: 'completed',
    current_step: 'compatibility_report',
    completed_steps: 8,
    total_steps: 8,
    current_document_id: 'chapter-2',
    word_count_generated: 900,
    last_trace_id: 'compatibility_report',
    can_resume: true,
  },
  steps: [],
  phase_trace: [
    {
      phase_id: 'outline',
      phase_label: 'Outline',
      route_mode: 'decomposed',
      status: 'completed',
      elapsed_task_ms: 120,
      elapsed_overall_ms: 120,
      summary: 'Scenario premise accepted.',
    },
    {
      phase_id: 'assembly',
      phase_label: 'Assembly',
      route_mode: 'decomposed',
      status: 'completed',
      elapsed_task_ms: 150,
      elapsed_overall_ms: 900,
      summary: 'Phase artifacts assembled.',
    },
  ],
  phase_artifacts: [
    {
      phase_id: 'assembly',
      artifact_path: '/tmp/storywriter-us84/runs/route-run/phases/assembly.json',
      summary: 'Phase artifacts assembled.',
    },
  ],
  aggregation_summary: {
    finding_count: 1,
    high_count: 0,
    warning_count: 0,
    info_count: 1,
    duplicate_findings_removed: 0,
    summary: '1 finding.',
  },
  safe_resume_point: {
    step_id: 'assembly',
    phase_id: 'assembly',
    artifact_path: '/tmp/storywriter-us84/runs/route-run/phases/assembly.json',
  },
  context_choices: [],
  quality_findings: [
    {
      id: 'info-1',
      severity: 'Info',
      category: 'prose_quality',
      message: 'Generated chapters reached deterministic harness coverage.',
      document_id: 'story-main',
    },
  ],
  warnings: [],
};

/**
 * Stores the quality Result value used by the Profile routed decomposition workflow.
 */
const qualityResult: StoryQualityEvaluationResult = {
  run_id: 'quality-route',
  status: 'completed',
  route_mode: 'decomposed',
  route_reason: 'Model profile enables large-task decomposition for story_quality_evaluation.',
  rubric_version: 'story-quality-v1',
  evaluator_type: 'automated_local_rubric',
  overall_score: 3.8,
  scores: {
    narrative_coherence: 3.8,
    character_consistency: 3.8,
    voice: 3.8,
    pacing: 3.8,
    scene_craft: 3.8,
    emotional_believability: 3.8,
    continuity: 3.8,
    prose_quality: 3.8,
    response_format_adherence: 5,
  },
  findings: [
    {
      id: 'voice-1',
      severity: 'Warning',
      dimension: 'voice',
      document_id: 'chapter-1',
      kind: 'weakness',
      location_hint: 'whole manuscript',
      message: 'Voice needs review.',
      suggested_improvement: 'Vary diction and sentence texture.',
    },
  ],
  metrics: [],
  summary: 'Story quality score 3.8/5.0.',
  report_path: '/tmp/storywriter-us84/evaluations/quality-route.json',
  phase_trace: [
    {
      phase_id: 'section_scoring',
      phase_label: 'Section Scoring',
      route_mode: 'decomposed',
      status: 'completed',
      elapsed_task_ms: 50,
      elapsed_overall_ms: 50,
      summary: 'Documents scored independently.',
    },
    {
      phase_id: 'final_summary',
      phase_label: 'Final Summary',
      route_mode: 'decomposed',
      status: 'completed',
      elapsed_task_ms: 40,
      elapsed_overall_ms: 250,
      summary: 'Final summary written.',
    },
  ],
  phase_artifacts: [],
  aggregation_summary: {
    finding_count: 1,
    high_count: 0,
    warning_count: 1,
    info_count: 0,
    duplicate_findings_removed: 0,
    summary: '1 finding.',
  },
  safe_resume_point: {
    step_id: 'final_summary',
    phase_id: 'final_summary',
    artifact_path: '/tmp/storywriter-us84/evaluations/quality-route-phases/final_summary.json',
  },
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes decomposed long-form route labels and phase state.
 */
it('summarizes decomposed long-form route labels and phase state', () => {
  expect(summarizeLongFormHarnessResult(longFormResult)).toMatchObject({
    routeLabel: 'decomposed route',
    currentPhaseLabel: 'Assembly · completed',
    safeResumeLabel: 'assembly',
  });
});

/**
 * Covers the behavior where the app renders decomposed generation and story-quality phase traces.
 */
it('renders decomposed generation and story-quality phase traces', () => {
  render(<LongFormGenerationHarnessView result={longFormResult} />);

  expect(screen.getByText('decomposed route')).toBeInTheDocument();
  expect(screen.getByRole('region', { name: 'Harness phase trace' })).toBeInTheDocument();
  expect(screen.getByText('Assembly')).toBeInTheDocument();
  expect(screen.getByText(/Phase artifacts assembled/)).toBeInTheDocument();
});

/**
 * Covers the behavior where the app summarizes and renders decomposed story-quality route labels.
 */
it('summarizes and renders decomposed story-quality route labels', () => {
  expect(summarizeStoryQualityResult(qualityResult)).toMatchObject({
    routeLabel: 'decomposed route',
    currentPhaseLabel: 'Final Summary · completed',
    safeResumeLabel: 'final_summary',
  });

  render(<StoryQualityEvaluationView result={qualityResult} />);

  expect(screen.getByText('decomposed route')).toBeInTheDocument();
  expect(screen.getByRole('region', { name: 'Story quality phase trace' })).toBeInTheDocument();
  expect(screen.getByText('Section Scoring')).toBeInTheDocument();
  expect(screen.getByText('Final Summary')).toBeInTheDocument();
});
