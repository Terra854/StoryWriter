/**
 * Defines TypeScript contracts for Context assembly from worldbuilding. These shapes mirror
 * backend responses, project files, or shared UI state used by the ai code.
 */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type {
  AssistantActiveDocument,
  AssistantContextDocumentInput,
  AssistantLoadedDocumentInput,
} from './assistant-chat.types';
import type { PinContextCandidate } from '../context/pin-context-entries.types';

/**
 * Describes the Context Assembly Item shape used by the Context assembly from worldbuilding
 * workflow.
 */
export interface ContextAssemblyItem {
  item_type: string;
  id: string;
  title: string;
  content: string;
  reason: string;
  priority: number;
}

/**
 * Describes the Context Assembly Plan shape used by the Context assembly from worldbuilding
 * workflow.
 */
export interface ContextAssemblyPlan {
  id: string;
  workflow: string;
  included: ContextAssemblyItem[];
  excluded: ContextAssemblyItem[];
  truncated: ContextAssemblyItem[];
  estimated_input_tokens: number;
  limit: number;
}

/**
 * Describes the Context Assembly Input shape used by the Context assembly from worldbuilding
 * workflow.
 */
export interface ContextAssemblyInput {
  workflow?: string | null;
  storyId?: string | null;
  documentId?: string | null;
  question?: string | null;
  loadedDocument?: AssistantLoadedDocumentInput | null;
  loadedContextDocuments?: AssistantLoadedDocumentInput[];
  contextDocuments?: AssistantContextDocumentInput[];
  contextLimit?: number | null;
}

/**
 * Describes the Context Assembly Response shape used by the Context assembly from
 * worldbuilding workflow.
 */
export interface ContextAssemblyResponse {
  active_document: AssistantActiveDocument;
  context_plan: ContextAssemblyPlan;
  context_candidates: PinContextCandidate[];
  workspace: ProjectWorkspace;
}
