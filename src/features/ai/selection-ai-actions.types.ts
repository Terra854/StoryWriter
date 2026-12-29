/**
 * Defines TypeScript contracts for Selection ai actions. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
import type { AiApproval } from './ai-operation';
import type {
  AssistantContextDocumentInput,
  AssistantLoadedDocumentInput,
  AssistantPreparedRequest,
  AssistantRetrievalStep,
  StructuredAssistantResponse,
} from './assistant-chat.types';

/**
 * Names the Selection Ai Workflow contract so related code can share one typed shape.
 */
export type SelectionAiWorkflow = 'rewrite' | 'expand' | 'condense' | 'continue';
/**
 * Names the Staged Ai Edit Workflow contract so related code can share one typed shape.
 */
export type StagedAiEditWorkflow = SelectionAiWorkflow | 'assistant_chat' | 'revision_history';

/**
 * Describes the Selection Text Range shape used by the Selection ai actions workflow.
 */
export interface SelectionTextRange {
  start: number;
  end: number;
  text: string;
}

/**
 * Describes the Selection Ai Action Input shape used by the Selection ai actions workflow.
 */
export interface SelectionAiActionInput {
  aiOperation?: AiApproval;
  storyId: string;
  documentId: string;
  workflow: SelectionAiWorkflow;
  instruction?: string | null;
  /** Only continuation may insert at a collapsed cursor or request following prose. */
  maxWords?: number;
  includeFollowing?: boolean;
  selection: SelectionTextRange;
  loadedDocument: AssistantLoadedDocumentInput;
  loadedContextDocuments?: AssistantLoadedDocumentInput[];
  contextDocuments?: AssistantContextDocumentInput[];
  modelResponse?: string | null;
  modelResponses?: string[];
}

/**
 * Describes the Selection Ai Suggestion Hunk shape used by the Selection ai actions workflow.
 */
export interface SelectionAiSuggestionHunk {
  id: string;
  rangeStart: number;
  rangeEnd: number;
  originalText: string;
  replacementText: string;
  status: 'pending' | 'accepted' | 'rejected';
}

/**
 * Describes the Selection Ai Suggestion shape used by the Selection ai actions workflow.
 */
export interface SelectionAiSuggestion {
  /** Local session and tab identity attached before a proposal becomes actionable. */
  targetId?: string;
  id: string;
  workflow: StagedAiEditWorkflow;
  title: string;
  explanation: string;
  rangeStart: number;
  rangeEnd: number;
  originalText: string;
  replacementText: string;
  hunks: SelectionAiSuggestionHunk[];
}

/**
 * Describes the Selection Ai Action Response shape used by the Selection ai actions workflow.
 */
export interface SelectionAiActionResponse {
  parsed_response: StructuredAssistantResponse;
  prepared_request: AssistantPreparedRequest;
  retrieval_steps?: AssistantRetrievalStep[];
  suggestion: SelectionAiSuggestion;
  workspace?: unknown;
}
