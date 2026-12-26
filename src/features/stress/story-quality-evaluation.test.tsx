/**
 * Tests Story quality evaluation behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Story Quality Evaluation.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryQualityEvaluationView } from './story-quality-evaluation';
import {
  storyQualityCanRun,
  storyQualityDisabledReason,
  summarizeStoryQualityResult,
} from './story-quality-evaluation.store';
import type {
  StoryQualityEvaluationRequest,
  StoryQualityEvaluationResult,
} from './story-quality-evaluation.types';

/**
 * Stores the request value used by the Story quality evaluation workflow.
 */
const request: StoryQualityEvaluationRequest = {
  run_id: 'quality-run',
  output_dir: '/tmp/storywriter-us72',
  documents: [
    {
      document_id: 'chapter-1',
      title: 'Chapter 1',
      content: 'Mara crossed the cold bridge because the bell had rung.',
    },
  ],
};

/**
 * Stores the result value used by the Story quality evaluation workflow.
 */
const result: StoryQualityEvaluationResult = {
  run_id: 'quality-run',
  status: 'completed',
  rubric_version: 'story-quality-v1',
  evaluator_type: 'automated_local_rubric',
  overall_score: 3.6,
  scores: {
    narrative_coherence: 3.8,
    character_consistency: 3.4,
    voice: 3.6,
    pacing: 3.5,
    scene_craft: 3.2,
    emotional_believability: 3.1,
    continuity: 4.4,
    prose_quality: 3.5,
    response_format_adherence: 5,
  },
  findings: [
    {
      id: 'scene-craft-1',
      severity: 'Warning',
      dimension: 'scene_craft',
      document_id: 'chapter-1',
      kind: 'weakness',
      location_hint: 'whole manuscript',
      message: 'scene_craft scored 3.2; the manuscript is serviceable but thin here.',
      suggested_improvement: 'Anchor the scene in concrete action.',
    },
    {
      id: 'continuity-1',
      severity: 'Info',
      dimension: 'continuity',
      document_id: 'chapter-1',
      kind: 'strength',
      location_hint: 'whole manuscript',
      message: 'continuity scored 4.4; this is a relative strength for this run.',
      suggested_improvement: 'Resolve repeated beats before comparing runs.',
    },
  ],
  metrics: [
    {
      document_id: 'chapter-1',
      word_count: 10,
      paragraph_count: 1,
      dialogue_count: 0,
      sensory_detail_hits: 1,
      concrete_action_hits: 1,
      repeated_line_count: 0,
    },
  ],
  summary: 'Story quality score 3.6/5.0 with 1 strength(s) and 1 weakness finding(s).',
  report_path: '/tmp/storywriter-us72/evaluations/quality-run.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes story-quality results and validates run readiness.
 */
it('summarizes story-quality results and validates run readiness', () => {
  expect(storyQualityCanRun(request)).toBe(true);
  expect(storyQualityDisabledReason(request)).toBeNull();
  expect(storyQualityCanRun({ documents: [] })).toBe(false);
  expect(summarizeStoryQualityResult(result)).toMatchObject({
    statusLabel: 'completed · story-quality-v1',
    scoreLabel: '3.6 / 5.0',
    findingsLabel: '1 strengths · 1 weaknesses',
  });
});

/**
 * Covers the behavior where the app renders an internal story-quality view and runs the injected evaluator.
 */
it('renders an internal story-quality view and runs the injected evaluator', async () => {
  const onRun = vi.fn().mockResolvedValue(result);

  render(<StoryQualityEvaluationView request={request} onRun={onRun} />);

  expect(
    screen.getByRole('complementary', { name: 'Story quality evaluation' }),
  ).toBeInTheDocument();
  expect(screen.getByText('No evaluation loaded')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Run evaluation' }));

  expect(onRun).toHaveBeenCalledWith(request);
  expect(await screen.findByText('scene_craft')).toBeInTheDocument();
  expect(screen.getByText('3.6 / 5.0')).toBeInTheDocument();
  expect(
    screen.getByText('/tmp/storywriter-us72/evaluations/quality-run.json'),
  ).toBeInTheDocument();
});

/** New structural reports must distinguish unavailable literary judgments from zero. */
it('labels marker checks without ranking a document by style', () => {
  expect(
    summarizeStoryQualityResult({
      ...result,
      scores: { ...result.scores, prose_quality: null },
      findings: [{ ...result.findings[0], kind: 'format_marker' }],
    }),
  ).toMatchObject({
    scoreLabel: 'Format adherence 3.6 / 5.0',
    findingsLabel: '1 document flagged',
  });
});
