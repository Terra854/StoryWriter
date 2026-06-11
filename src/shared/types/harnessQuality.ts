/**
 * Defines shared TypeScript data contracts for Harness Quality. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface QualityEvaluation {
  id: string;
  runId: string;
  rubricVersion: string;
  findings: string[];
}

/**
 * Describes the Regression Record shape used by the Harness Quality workflow.
 */
export interface RegressionRecord {
  id: string;
  baselineRunId: string;
  candidateRunId: string;
  summary: string;
}
