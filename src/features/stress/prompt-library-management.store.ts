/**
 * Owns client-side state transitions for Prompt library management. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  PromptLibraryReport,
  PromptLibraryTemplateDetail,
  PromptLibraryTemplateSummary,
  PromptLibraryViewModel,
} from './prompt-library-management.types';

/**
 * Performs the summarize Prompt Library operation used by the Prompt library management
 * workflow.
 */
export function summarizePromptLibrary(
  templates: PromptLibraryTemplateSummary[],
  report: PromptLibraryReport | null = null,
): PromptLibraryViewModel {
  const categories = new Set(templates.map((template) => template.category));
  return {
    title: 'Prompt library',
    statusLabel: report ? report.status : 'Loaded from built-in templates',
    templateLabel: `${templates.length} template${templates.length === 1 ? '' : 's'}`,
    categoryLabel: `${categories.size} categor${categories.size === 1 ? 'y' : 'ies'}`,
    reportLabel: report?.report_path ?? 'No report written',
  };
}

/**
 * Performs the prompt Library Has Workflow operation used by the Prompt library management
 * workflow.
 */
export function promptLibraryHasWorkflow(
  templates: PromptLibraryTemplateSummary[],
  workflow: string,
): boolean {
  return templates.some((template) => template.workflow === workflow);
}

/**
 * Describes the Prompt Library Store shape used by the Prompt library management workflow.
 */
interface PromptLibraryStore {
  loading: boolean;
  templates: PromptLibraryTemplateSummary[];
  selected: PromptLibraryTemplateDetail | null;
  report: PromptLibraryReport | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setTemplates: (templates: PromptLibraryTemplateSummary[]) => void;
  setSelected: (selected: PromptLibraryTemplateDetail | null) => void;
  setReport: (report: PromptLibraryReport | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Prompt library management workflow.
 */
export const usePromptLibraryStore = create<PromptLibraryStore>((set) => ({
  loading: false,
  templates: [],
  selected: null,
  report: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setTemplates: (templates) => set({ templates, error: null }),
  setSelected: (selected) => set({ selected, error: null }),
  setReport: (report) => set({ report, error: null }),
  setError: (error) => set({ error }),
}));
