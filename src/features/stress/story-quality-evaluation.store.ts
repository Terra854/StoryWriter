/**
 * Owns client-side state transitions for Story quality evaluation. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  StoryQualityEvaluationRequest,
  StoryQualityEvaluationResult,
  StoryQualityEvaluationViewModel,
} from './story-quality-evaluation.types';

/**
 * Performs the story Quality Can Run operation used by the Story quality evaluation workflow.
 */
export function storyQualityCanRun(
  request: Partial<StoryQualityEvaluationRequest> | null,
): boolean {
  return Boolean(request?.documents?.some((document) => document.content.trim()));
}

/**
 * Performs the story Quality Disabled Reason operation used by the Story quality evaluation
 * workflow.
 */
export function storyQualityDisabledReason(
  request: Partial<StoryQualityEvaluationRequest> | null,
): string | null {
  if (!request?.documents?.length) {
    return 'Add at least one generated document before running quality evaluation.';
  }
  if (!request.documents.some((document) => document.content.trim())) {
    return 'Quality evaluation needs prose content to score.';
  }
  return null;
}

/**
 * Performs the summarize Story Quality Result operation used by the Story quality evaluation
 * workflow.
 */
export function summarizeStoryQualityResult(
  result: StoryQualityEvaluationResult | null,
): StoryQualityEvaluationViewModel {
  if (!result) {
    return {
      title: 'Story quality evaluation',
      statusLabel: 'No evaluation loaded',
      scoreLabel: 'No score yet',
      findingsLabel: 'No findings recorded',
      reportLabel: 'No report written',
      routeLabel: 'Route not selected',
      currentPhaseLabel: 'No phase trace',
      elapsedLabel: '0s task · 0s total',
      safeResumeLabel: 'No resume point',
    };
  }

  // Legacy scorecards retain their numeric dimensions and strength labels.
  const formatOnly = result.scores.prose_quality === null;
  const flagged = result.findings.filter((finding) => finding.kind === 'format_marker').length;
  const strengths = result.findings.filter((finding) => finding.kind === 'strength').length;
  const weaknesses = result.findings.filter((finding) => finding.kind === 'weakness').length;
  const phases = result.phase_trace ?? [];
  const currentPhase = phases.length ? phases[phases.length - 1] : undefined;
  const elapsedTask = Math.round((currentPhase?.elapsed_task_ms ?? 0) / 1000);
  const elapsedOverall = Math.round((currentPhase?.elapsed_overall_ms ?? 0) / 1000);

  return {
    title: 'Story quality evaluation',
    statusLabel: `${result.status} · ${result.rubric_version}`,
    scoreLabel: `${formatOnly ? 'Format adherence ' : ''}${result.overall_score.toFixed(1)} / 5.0`,
    findingsLabel: formatOnly
      ? `${flagged} ${flagged === 1 ? 'document' : 'documents'} flagged`
      : `${strengths} strengths · ${weaknesses} weaknesses`,
    reportLabel: result.report_path ?? 'Report not written',
    routeLabel: `${result.route_mode ?? 'direct'} route`,
    currentPhaseLabel: currentPhase
      ? `${currentPhase.phase_label} · ${currentPhase.status}`
      : 'No phase trace',
    elapsedLabel: `${elapsedTask}s task · ${elapsedOverall}s total`,
    safeResumeLabel: result.safe_resume_point?.phase_id ?? 'No resume point',
  };
}

/**
 * Describes the Story Quality Store shape used by the Story quality evaluation workflow.
 */
interface StoryQualityStore {
  loading: boolean;
  result: StoryQualityEvaluationResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: StoryQualityEvaluationResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Story quality evaluation workflow.
 */
export const useStoryQualityStore = create<StoryQualityStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
