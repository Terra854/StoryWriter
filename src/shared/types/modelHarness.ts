/**
 * Defines shared TypeScript data contracts for Model Harness. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export type ModelCompatibilityStatus = 'untested' | 'passed' | 'warning' | 'failed';

/**
 * Describes the Model Profile shape used by the Model Harness workflow.
 */
export interface ModelProfile {
  id: string;
  name: string;
  modelServiceAddress: string;
  modelName: string;
  requestMode: 'chat' | 'completion';
  contextLimit: number;
  structuredOutputReliability: 'unknown' | 'low' | 'medium' | 'high';
  longFormSuitability: 'unknown' | 'low' | 'medium' | 'high';
  capabilityNotes: string[];
  compatibilityStatus: ModelCompatibilityStatus;
}
