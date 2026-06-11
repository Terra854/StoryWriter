/**
 * Owns client-side state transitions for Long form generation. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  LongFormGenerationRequest,
  LongFormGenerationResult,
  LongFormHarnessViewModel,
} from './long-form-generation.types';

/**
 * Performs the long Form Harness Can Run operation used by the Long form generation workflow.
 */
export function longFormHarnessCanRun(request: Partial<LongFormGenerationRequest> | null): boolean {
  if (!request) return false;
  return Boolean(request.output_dir?.trim() && (request.scenario || request.scenario_path?.trim()));
}

/**
 * Performs the long Form Harness Disabled Reason operation used by the Long form generation
 * workflow.
 */
export function longFormHarnessDisabledReason(
  request: Partial<LongFormGenerationRequest> | null,
): string | null {
  if (!request?.output_dir?.trim()) {
    return 'Choose an output directory before running the harness.';
  }
  if (!request.scenario && !request.scenario_path?.trim()) {
    return 'Choose a scenario fixture or provide inline scenario data.';
  }
  return null;
}

/**
 * Performs the summarize Long Form Harness Result operation used by the Long form generation
 * workflow.
 */
export function summarizeLongFormHarnessResult(
  result: LongFormGenerationResult | null,
): LongFormHarnessViewModel {
  if (!result) {
    return {
      title: 'Long-form generation harness',
      statusLabel: 'No run loaded',
      artifactLabel: 'No generated artifact yet',
      contextLabel: 'No context choices recorded',
      qualityLabel: 'No quality findings recorded',
      routeLabel: 'Route not selected',
      currentPhaseLabel: 'No phase trace',
      elapsedLabel: '0s task · 0s total',
      safeResumeLabel: 'No resume point',
      canOpenReport: false,
    };
  }

  const phases = result.phase_trace ?? [];
  const currentPhase = phases.length ? phases[phases.length - 1] : undefined;
  const elapsedTask = Math.round((currentPhase?.elapsed_task_ms ?? 0) / 1000);
  const elapsedOverall = Math.round((currentPhase?.elapsed_overall_ms ?? 0) / 1000);

  return {
    title: 'Long-form generation harness',
    statusLabel: `${result.status} · ${result.run_status.completed_steps}/${result.run_status.total_steps} steps`,
    artifactLabel: `${result.summary.chapters} chapters · ${result.summary.word_count} words`,
    contextLabel: `${result.context_choices.length} context choice${result.context_choices.length === 1 ? '' : 's'} traced`,
    qualityLabel: `${result.quality_findings.length} finding${result.quality_findings.length === 1 ? '' : 's'} · score ${result.summary.quality_score.toFixed(1)}`,
    routeLabel: `${result.route_mode ?? 'direct'} route`,
    currentPhaseLabel: currentPhase
      ? `${currentPhase.phase_label} · ${currentPhase.status}`
      : 'No phase trace',
    elapsedLabel: `${elapsedTask}s task · ${elapsedOverall}s total`,
    safeResumeLabel: result.safe_resume_point?.phase_id ?? 'No resume point',
    canOpenReport: Boolean(result.outputs.run_report_path),
  };
}

/**
 * Describes the Long Form Harness Store shape used by the Long form generation workflow.
 */
interface LongFormHarnessStore {
  loading: boolean;
  result: LongFormGenerationResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: LongFormGenerationResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Long form generation workflow.
 */
export const useLongFormHarnessStore = create<LongFormHarnessStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
