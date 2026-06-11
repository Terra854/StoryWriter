/**
 * Defines shared TypeScript data contracts for Stress Harness. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface StressScenario {
  id: string;
  title: string;
  genre: string;
  targetWordCount: number;
  modelProfileId: string;
}

/**
 * Describes the Stress Run Summary shape used by the Stress Harness workflow.
 */
export interface StressRunSummary {
  id: string;
  scenarioId: string;
  status: 'queued' | 'running' | 'paused' | 'completed' | 'failed' | 'canceled';
  completedSteps: number;
  totalSteps: number;
  outputPath?: string;
}
