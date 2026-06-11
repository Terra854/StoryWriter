/**
 * Owns client-side state transitions for Generated test project fixtures. Views use this store
 * so loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  GeneratedFixtureViewModel,
  GeneratedTestProjectFixtureRequest,
  GeneratedTestProjectFixtureResult,
} from './generated-test-project-fixtures.types';

/**
 * Performs the generated Fixture Can Run operation used by the Generated test project fixtures
 * workflow.
 */
export function generatedFixtureCanRun(
  request: Partial<GeneratedTestProjectFixtureRequest> | null,
): boolean {
  return Boolean(
    request?.output_dir?.trim() && (request.scenario || request.scenario_path?.trim()),
  );
}

/**
 * Performs the generated Fixture Disabled Reason operation used by the Generated test project
 * fixtures workflow.
 */
export function generatedFixtureDisabledReason(
  request: Partial<GeneratedTestProjectFixtureRequest> | null,
): string | null {
  if (!request?.output_dir?.trim()) return 'Choose an output directory for generated fixtures.';
  if (!request.scenario && !request.scenario_path?.trim()) {
    return 'Choose a scenario fixture or provide inline scenario data.';
  }
  return null;
}

/**
 * Performs the summarize Generated Fixture operation used by the Generated test project
 * fixtures workflow.
 */
export function summarizeGeneratedFixture(
  result: GeneratedTestProjectFixtureResult | null,
): GeneratedFixtureViewModel {
  if (!result) {
    return {
      statusLabel: 'No fixture generated',
      projectLabel: 'No project artifact yet',
      contentLabel: 'No generated content yet',
      reportLabel: 'No run report written',
    };
  }
  return {
    statusLabel: `${result.status} · ${result.scenario_id}`,
    projectLabel: result.project_path,
    contentLabel: `${result.story_count} stories · ${result.document_count} documents · ${result.world_entry_count} world entries`,
    reportLabel: result.run_report_path,
  };
}

/**
 * Describes the Generated Fixture Store shape used by the Generated test project fixtures
 * workflow.
 */
interface GeneratedFixtureStore {
  loading: boolean;
  result: GeneratedTestProjectFixtureResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: GeneratedTestProjectFixtureResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Generated test project fixtures workflow.
 */
export const useGeneratedFixtureStore = create<GeneratedFixtureStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
