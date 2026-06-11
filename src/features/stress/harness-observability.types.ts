/**
 * Defines TypeScript contracts for Harness observability. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
export interface HarnessObservabilityReportRequest {
  output_dir?: string;
  trace_path?: string | null;
  include_samples?: boolean;
}

/**
 * Describes the Harness Observability Trace Event shape used by the Harness observability
 * workflow.
 */
export interface HarnessObservabilityTraceEvent {
  id: string;
  run_id: string;
  sequence: number;
  workflow: string;
  phase: string;
  status: string;
  summary: string;
  elapsed_ms?: number | null;
  artifact_path?: string | null;
  diagnostic_tags: string[];
  metadata: unknown;
}

/**
 * Describes the Harness Observability Phase Count shape used by the Harness observability
 * workflow.
 */
export interface HarnessObservabilityPhaseCount {
  phase: string;
  count: number;
}

/**
 * Describes the Harness Observability Diagnostic shape used by the Harness observability
 * workflow.
 */
export interface HarnessObservabilityDiagnostic {
  severity: string;
  category: string;
  message: string;
  event_id?: string | null;
}

/**
 * Describes the Harness Observability Report shape used by the Harness observability workflow.
 */
export interface HarnessObservabilityReport {
  status: string;
  run_id: string;
  event_count: number;
  workflows: string[];
  phase_counts: HarnessObservabilityPhaseCount[];
  events: HarnessObservabilityTraceEvent[];
  diagnostics: HarnessObservabilityDiagnostic[];
  trace_path?: string | null;
  report_path?: string | null;
  warnings: string[];
}

/**
 * Describes the Harness Observability View Model shape used by the Harness observability
 * workflow.
 */
export interface HarnessObservabilityViewModel {
  title: string;
  statusLabel: string;
  eventLabel: string;
  phaseLabel: string;
  diagnosticLabel: string;
  reportLabel: string;
}
