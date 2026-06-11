/**
 * Covers the Profile routed harness decomposition workflow at the React integration layer.
 * These tests document the expected user flow and component collaboration.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { LongFormGenerationHarnessView } from '../../src/features/stress/long-form-generation';
import { StoryQualityEvaluationView } from '../../src/features/stress/story-quality-evaluation';
import type {
  LongFormGenerationRequest,
  LongFormGenerationResult,
} from '../../src/features/stress/long-form-generation.types';
import type {
  StoryQualityEvaluationRequest,
  StoryQualityEvaluationResult,
} from '../../src/features/stress/story-quality-evaluation.types';

/**
 * Stores the request value used by the Profile routed harness decomposition workflow.
 */
const request: LongFormGenerationRequest = {
  output_dir: '/tmp/storywriter-us84',
  model_service_address: 'mock://profile-routed',
  model_profile: {
    name: 'Sparse local',
    model_name: 'mock-sparse',
    decomposition_enabled: true,
    context_limit: 16000,
  },
  scenario: {
    id: 'profile-routed-integration',
    name: 'Profile Routed Integration',
    genre: 'fantasy',
    target_length_words: 2400,
    story_count: 1,
    worldbuilding_density: 'dense',
    timeline_complexity: 'linear',
    fixture: {
      mode: 'generate',
      seed: 'integration',
      required_categories: ['characters'],
      intentional_contradictions: 0,
    },
    workflows: ['outline_story', 'quality_evaluate'],
    context_combinations: [{ name: 'automatic context', mode: 'automatic' }],
    evaluation_goals: ['compare direct and decomposed routes'],
  },
  max_chapters: 2,
  max_words: 420,
};

/**
 * Stores the long Form Result value used by the Profile routed harness decomposition workflow.
 */
const longFormResult: LongFormGenerationResult = {
  run_id: 'profile-routed-integration',
  status: 'completed',
  route_mode: 'decomposed',
  route_reason: 'Model profile enables large-task decomposition for long_form_generation.',
  project_path: '/tmp/storywriter-us84/fixtures/project',
  outputs: {
    manuscript_paths: ['stories/story-main/manuscript/chapter-1.md'],
    trace_path: '/tmp/storywriter-us84/runs/profile-routed-integration/trace.jsonl',
    evaluation_path: '/tmp/storywriter-us84/evaluations/profile-routed-integration.json',
    compatibility_report_path:
      '/tmp/storywriter-us84/reports/profile-routed-integration-compatibility.json',
    run_report_path: '/tmp/storywriter-us84/reports/profile-routed-integration-run.json',
  },
  summary: {
    word_count: 420,
    chapters: 2,
    structured_response_success_rate: 1,
    quality_score: 4,
    continuity_issues_open: 0,
  },
  run_status: {
    run_id: 'profile-routed-integration',
    status: 'completed',
    current_step: 'compatibility_report',
    completed_steps: 8,
    total_steps: 8,
    word_count_generated: 420,
    can_resume: true,
  },
  steps: [],
  phase_trace: [
    {
      phase_id: 'outline',
      phase_label: 'Outline',
      route_mode: 'decomposed',
      status: 'completed',
      summary: 'Outline accepted.',
    },
    {
      phase_id: 'assembly',
      phase_label: 'Assembly',
      route_mode: 'decomposed',
      status: 'completed',
      summary: 'Final run assembled.',
    },
  ],
  phase_artifacts: [],
  aggregation_summary: {
    finding_count: 0,
    high_count: 0,
    warning_count: 0,
    info_count: 0,
    duplicate_findings_removed: 0,
    summary: 'No findings.',
  },
  safe_resume_point: {
    step_id: 'assembly',
    phase_id: 'assembly',
    artifact_path: '/tmp/storywriter-us84/runs/profile-routed-integration/phases/assembly.json',
  },
  context_choices: [],
  quality_findings: [],
  warnings: [],
};

/**
 * Stores the quality Request value used by the Profile routed harness decomposition workflow.
 */
const qualityRequest: StoryQualityEvaluationRequest = {
  run_id: 'profile-routed-quality-integration',
  output_dir: '/tmp/storywriter-us84',
  model_profile: request.model_profile,
  documents: [
    {
      document_id: 'chapter-1',
      title: 'Chapter 1',
      content: 'Mara crossed the bridge because the bell had rung.',
    },
  ],
};

/**
 * Stores the quality Result value used by the Profile routed harness decomposition workflow.
 */
const qualityResult: StoryQualityEvaluationResult = {
  run_id: 'profile-routed-quality-integration',
  status: 'completed',
  route_mode: 'decomposed',
  route_reason: 'Model profile enables large-task decomposition for story_quality_evaluation.',
  rubric_version: 'story-quality-v1',
  evaluator_type: 'automated_local_rubric',
  overall_score: 4,
  scores: {
    narrative_coherence: 4,
    character_consistency: 4,
    voice: 4,
    pacing: 4,
    scene_craft: 4,
    emotional_believability: 4,
    continuity: 4,
    prose_quality: 4,
    response_format_adherence: 5,
  },
  findings: [],
  metrics: [],
  summary: 'Story quality score 4.0/5.0.',
  phase_trace: [
    {
      phase_id: 'section_scoring',
      phase_label: 'Section Scoring',
      route_mode: 'decomposed',
      status: 'completed',
      summary: 'Section scored.',
    },
    {
      phase_id: 'final_summary',
      phase_label: 'Final Summary',
      route_mode: 'decomposed',
      status: 'completed',
      summary: 'Final summary written.',
    },
  ],
  phase_artifacts: [],
  aggregation_summary: {
    finding_count: 0,
    high_count: 0,
    warning_count: 0,
    info_count: 0,
    duplicate_findings_removed: 0,
    summary: 'No findings.',
  },
  safe_resume_point: {
    step_id: 'final_summary',
    phase_id: 'final_summary',
    artifact_path: '/tmp/storywriter-us84/evaluations/final_summary.json',
  },
  warnings: [],
};

/**
 * Covers the behavior where the app shows decomposed route traces for generation and evaluation workflows.
 */
it('shows decomposed route traces for generation and evaluation workflows', () => {
  render(<LongFormGenerationHarnessView request={request} result={longFormResult} />);

  expect(screen.getByText('decomposed route')).toBeInTheDocument();
  expect(screen.getByText('Assembly')).toBeInTheDocument();
  expect(screen.getByText(/Safe resume/)).toBeInTheDocument();

  render(<StoryQualityEvaluationView request={qualityRequest} result={qualityResult} />);

  expect(screen.getAllByText('decomposed route').length).toBeGreaterThanOrEqual(2);
  expect(screen.getByText('Section Scoring')).toBeInTheDocument();
  expect(screen.getByText('Final Summary')).toBeInTheDocument();
});
