/**
 * Defines shared TypeScript data contracts for Context Assembly. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface ContextItem {
  type: string;
  id: string;
  title: string;
  content: string;
  reason: string;
  priority: number;
}

/**
 * Describes the Context Assembly Plan shape used by the Context Assembly workflow.
 */
export interface ContextAssemblyPlan {
  id: string;
  workflow: string;
  included: ContextItem[];
  excluded: ContextItem[];
  truncated: ContextItem[];
  estimatedInputTokens: number;
  limit: number;
}
