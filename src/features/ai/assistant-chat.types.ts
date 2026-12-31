/**
 * Defines TypeScript contracts for Assistant chat. These shapes mirror backend responses,
 * project files, or shared UI state used by the ai code.
 */
import type { SourceExcerpt } from '../search/story-memory.types';
import type { AiApproval } from './ai-operation';
import type { ProjectWorkspace, ProjectDocumentContent } from '../workspace/projectWorkspace.types';
import type { PinContextCandidate } from '../context/pin-context-entries.types';
import type { ContextAssemblyPlan } from './context-assembly-from-worldbuilding.types';
import type { AssistantChatStagedEdit } from './assistant-chat-staged-edits.types';

// Author intent is request-local and does not grant access to additional documents.
export interface AssistantCreativeRequest {
  action: 'ask' | 'explore' | 'revise';
  focus: 'general' | 'plot' | 'scene' | 'motivation';
  reuse?: { label: string; text: string };
}

/** Stable ordinals prevent dismissing one idea from relabeling the remaining options. */
export interface AssistantAlternative {
  ordinal: number;
  title: string;
  idea: string;
  tradeoff: string;
}

/** A passage is bound to its original draft, never searched for by text in a different tab. */
export interface AskSelectionAttachment {
  projectId: string;
  storyId: string;
  documentId: string;
  generation: number;
  start: number;
  end: number;
  text: string;
  scope: 'selection' | 'scene' | 'chapter';
}

/**
 * Describes the Assistant Chat Input shape used by the Assistant chat workflow.
 */
export interface AssistantChatInput {
  selectionAttachment?: AskSelectionAttachment;
  creative?: AssistantCreativeRequest;
  aiOperation?: AiApproval;
  storyId: string;
  documentId: string;
  question: string;
  modelProfileId?: string | null;
  samplingMode?: 'drafting' | 'editing' | string;
  conversationTurns?: AssistantConversationTurnInput[];
  loadedDocument?: AssistantLoadedDocumentInput | null;
  loadedContextDocuments?: AssistantLoadedDocumentInput[];
  contextDocuments?: AssistantContextDocumentInput[];
  modelResponse?: string | null;
  modelResponses?: string[];
}

/**
 * Describes the Assistant Chat Progress Event shape used by the Assistant chat workflow.
 */
export interface AssistantChatProgressEvent {
  request_id: string;
  project_path: string;
  story_id?: string | null;
  document_id?: string | null;
  workflow: string;
  task: string;
  label: string;
  status: 'running' | 'completed' | 'error' | string;
  detail?: string | null;
  pass_number: number;
  attempt?: number | null;
  task_elapsed_seconds: number;
  overall_elapsed_seconds: number;
}

/**
 * Describes the Assistant Conversation Turn Input shape used by the Assistant chat workflow.
 */
export interface AssistantConversationTurnInput {
  role: 'user' | 'assistant' | string;
  text: string;
}

/**
 * Describes the Assistant Loaded Document Input shape used by the Assistant chat workflow.
 */
export interface AssistantLoadedDocumentInput {
  storyId: string;
  documentId: string;
  title: string;
  content: string;
  wordCount: number;
  sceneCount: number;
}

/**
 * Describes the Assistant Context Document Input shape used by the Assistant chat workflow.
 */
export interface AssistantContextDocumentInput {
  storyId: string;
  documentId: string;
  source?: 'pinned' | 'requested' | 'automatic' | string | null;
  reason?: string | null;
  priority?: number | null;
}

/**
 * Describes the Assistant Chat Message shape used by the Assistant chat workflow.
 */
export interface AssistantChatMessage {
  /** Regeneration may repeat an intent, never an attachment or a dismissed option. */
  intent?: Omit<AssistantCreativeRequest, 'reuse'>;
  requiresAttachment?: boolean;
  alternatives?: AssistantAlternative[];
  /** Pending or failed questions and answers are visible locally but excluded from future history. */
  incomplete?: boolean;
  /** Local validation guidance is never attached to subsequent prompt messages. */
  reviewAdvice?: string[];
  /** Local links stay out of the historical role/text prompt projection. */
  evidence?: SourceExcerpt[];
  id: string;
  role: 'user' | 'assistant' | string;
  text: string;
  created_at: string;
  kind?: 'error' | string;
  retry?: AssistantRetryAction | null;
}

/**
 * Describes the Assistant Retry Action shape used by the Assistant chat workflow.
 */
export interface AssistantRetryAction {
  /** Local pointers only. A retry must reopen the current brief at a newly verified target. */
  writingStepId?: string;
  reopenWritingBrief?: boolean;
  intent?: Omit<AssistantCreativeRequest, 'reuse'>;
  kind: 'chat' | 'selection_edit' | string;
  question?: string;
  workflow?: string;
  label?: string;
  excludeMessageIds?: string[];
}

/**
 * Describes the Assistant Conversation shape used by the Assistant chat workflow.
 */
export interface AssistantConversation {
  id: string;
  project_id: string;
  active_document_id: string | null;
  messages: AssistantChatMessage[];
}

/**
 * Describes the Assistant Active Document shape used by the Assistant chat workflow.
 */
export interface AssistantActiveDocument {
  story_id: string;
  document_id: string;
  title: string;
  excerpt: string;
  word_count: number;
  scene_count: number;
}

/**
 * Describes the Assistant Prepared Request shape used by the Assistant chat workflow.
 */
export interface AssistantPreparedRequest {
  workflow: 'assistant_chat' | string;
  instruction_template_id: string;
  model_profile_id?: string | null;
  model_profile_name?: string | null;
  model_name?: string | null;
  active_document: AssistantActiveDocument;
  document_catalog?: AssistantAvailableDocument[];
  context_plan: ContextAssemblyPlan;
  context_candidates: PinContextCandidate[];
  messages: Array<{ role: string; content: string }>;
}

/**
 * Describes the Assistant Available Document shape used by the Assistant chat workflow.
 */
export interface AssistantAvailableDocument {
  story_id: string;
  document_id: string;
  title: string;
  document_type: 'manuscript' | 'world_entry' | string;
  status: string;
  kind?: string | null;
  pinned: boolean;
}

/**
 * Describes the Structured Assistant Response shape used by the Assistant chat workflow.
 */
export interface StructuredAssistantResponse {
  workflow: 'assistant_chat' | string;
  status: string;
  user_visible_text: string;
  proposed_actions: unknown[];
  metadata: Record<string, unknown>;
  warnings: string[];
  errors: string[];
}

/**
 * Describes the Assistant Chat Response shape used by the Assistant chat workflow.
 */
export interface AssistantChatResponse {
  conversation: AssistantConversation;
  assistant_message: AssistantChatMessage;
  parsed_response: StructuredAssistantResponse;
  prepared_request: AssistantPreparedRequest;
  retrieval_steps?: AssistantRetrievalStep[];
  staged_edit?: AssistantChatStagedEdit | null;
  decomposed_rewrite?: AssistantDecomposedRewriteTrace | null;
  workspace: ProjectWorkspace;
}

/**
 * Describes the Assistant Decomposed Rewrite Trace shape used by the Assistant chat workflow.
 */
export interface AssistantDecomposedRewriteTrace {
  status: string;
  phases: AssistantRewritePhaseTrace[];
  planned_sections: AssistantRewriteSectionPlan[];
  section_traces: AssistantRewriteSectionTrace[];
  warnings: string[];
  errors: string[];
}

/**
 * Describes the Assistant Rewrite Phase Trace shape used by the Assistant chat workflow.
 */
export interface AssistantRewritePhaseTrace {
  phase: string;
  status: string;
  summary: string;
}

/**
 * Describes the Assistant Rewrite Section Plan shape used by the Assistant chat workflow.
 */
export interface AssistantRewriteSectionPlan {
  section_id: string;
  title: string;
  range_start: number;
  range_end: number;
  reason: string;
}

/**
 * Describes the Assistant Rewrite Section Trace shape used by the Assistant chat workflow.
 */
export interface AssistantRewriteSectionTrace {
  section_id: string;
  title: string;
  range_start: number;
  range_end: number;
  status: string;
  attempts: number;
  summary: string;
  validation_errors: string[];
}

/**
 * Describes the Assistant Retrieval Step shape used by the Assistant chat workflow.
 */
export interface AssistantRetrievalStep {
  pass_number: number;
  requested_documents: AssistantRetrievalDocument[];
  continued: boolean;
}

/**
 * Describes the Assistant Retrieval Document shape used by the Assistant chat workflow.
 */
export interface AssistantRetrievalDocument {
  story_id: string;
  document_id: string;
  title: string;
  document_type: 'manuscript' | 'world_entry' | string;
  reason?: string | null;
  resolution: 'added' | 'already_in_context' | 'active_document' | 'not_found' | string;
}

/**
 * Names the Assistant Active Document Input contract so related code can share one typed
 * shape.
 */
export type AssistantActiveDocumentInput = Pick<
  ProjectDocumentContent,
  'story_id' | 'document_id' | 'title' | 'content' | 'word_count' | 'scene_count' | 'entity_links'
>;
