/**
 * Defines TypeScript contracts for Continuity audit. These shapes mirror backend responses,
 * project files, or shared UI state used by the continuity code.
 */
import type { EvidenceAnchor, SourceDependency, SourceKey } from '../search/story-memory.types';
import type { AiApproval } from '../ai/ai-operation';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type {
  AssistantActiveDocument,
  AssistantContextDocumentInput,
  AssistantLoadedDocumentInput,
  AssistantRetrievalStep,
  StructuredAssistantResponse,
} from '../ai/assistant-chat.types';
import type { ContextAssemblyPlan } from '../ai/context-assembly-from-worldbuilding.types';
import type { PinContextCandidate } from '../context/pin-context-entries.types';

/**
 * Describes the Continuity Audit Input shape used by the Continuity audit workflow.
 */
export interface ContinuityAuditInput {
  aiOperation?: AiApproval;
  storyId: string;
  documentId: string;
  loadedDocument: AssistantLoadedDocumentInput;
  loadedContextDocuments?: AssistantLoadedDocumentInput[];
  contextDocuments?: AssistantContextDocumentInput[];
  modelResponse?: string | null;
  modelResponses?: string[];
  maxPasses?: number | null;
}

/**
 * Describes the Continuity Worldbuilding Catalog Item shape used by the Continuity audit
 * workflow.
 */
export interface ContinuityWorldbuildingCatalogItem {
  id: string;
  entry_id: string;
  title: string;
  category_id: string;
  category_name?: string | null;
  status: string;
  aliases: string[];
  summary: string;
  pinned: boolean;
  timeline_hints?: number[];
}

/**
 * Describes the Continuity Prepared Request shape used by the Continuity audit workflow.
 */
export interface ContinuityPreparedRequest {
  workflow: 'continuity_audit' | string;
  instruction_template_id: string;
  model_profile_id?: string | null;
  model_profile_name?: string | null;
  model_name?: string | null;
  active_document: AssistantActiveDocument;
  worldbuilding_catalog: ContinuityWorldbuildingCatalogItem[];
  context_plan: ContextAssemblyPlan;
  context_candidates: PinContextCandidate[];
  messages: Array<{ role: string; content: string }>;
}

/**
 * Describes the Continuity Issue Range shape used by the Continuity audit workflow.
 */
export interface ContinuityIssueRange {
  start: number;
  end: number;
}

/**
 * Describes the Continuity Issue shape used by the Continuity audit workflow.
 */
export interface ContinuityIssue {
  story_id?: string | null;
  current_fact?: string | null;
  interpretation?: string | null;
  evidence?: EvidenceAnchor[];
  dependencies?: SourceDependency[];
  /** The source check covers quotations. The author decides whether the passages conflict. */
  verification?: 'verified' | 'unverified' | 'disputed';
  claim_kind?: 'record_conflict' | 'internal_contradiction' | 'observation' | 'unknown';
  id: string;
  document_id: string;
  range?: ContinuityIssueRange | null;
  severity: 'High' | 'Warning' | 'Info';
  message: string;
  related_entry_ids?: string[];
  related_fact_ids: string[];
  suggested_action?: string | null;
  suggested_edit?: ContinuityIssueSuggestedEdit | null;
  status: 'open' | 'resolved' | 'ignored' | 'planned_revision' | string;
}

/**
 * Describes the Continuity Issue Suggested Edit shape used by the Continuity audit workflow.
 */
export interface ContinuityIssueSuggestedEdit {
  original_text: string;
  replacement_text: string;
  range?: ContinuityIssueRange | null;
  review_mode?: string | null;
}

/**
 * Describes the Continuity Audit Response shape used by the Continuity audit workflow.
 */
export interface ContinuityAuditResponse {
  /** Per-target coverage and exact UTF-16 locations keyed by stable issue identity. */
  coverage?: {
    completed: string[];
    gaps?: Record<string, string>;
    unresolved_decisions?: ContinuityIssueState[];
    missing: string[];
    evidence: Record<string, AuditCitation[]>;
  } | null;
  parsed_response: StructuredAssistantResponse;
  prepared_request: ContinuityPreparedRequest;
  retrieval_steps: AssistantRetrievalStep[];
  issues: ContinuityIssue[];
  route_mode?: 'direct' | 'decomposed' | string;
  route_reason?: string;
  phase_trace?: ContinuityAuditPhaseTrace[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Continuity Audit Phase Trace shape used by the Continuity audit workflow.
 */
export interface ContinuityAuditPhaseTrace {
  phase: string;
  status: string;
  summary: string;
  pass_number: number;
  bounded_target?: string | null;
  task_elapsed_seconds: number;
  overall_elapsed_seconds: number;
}

/**
 * Describes the Continuity Issue State shape used by the Continuity audit workflow.
 */
export interface ContinuityIssueState {
  /** Only the guarded editorial list supplies an import token for a stored plan. */
  plan_key?: string | null;
  decision_key?: string | null;
  dependencies?: SourceDependency[];
  source?: SourceKey | null;
  document_id: string;
  issue_id: string;
  status: 'open' | 'resolved' | 'ignored' | 'planned_revision' | string;
  note?: string | null;
  updated_at: string;
}

/**
 * Describes the Continuity Issue State Response shape used by the Continuity audit workflow.
 */
export interface ContinuityIssueStateResponse {
  state: ContinuityIssueState;
  states: ContinuityIssueState[];
  workspace: ProjectWorkspace;
}

/** Identifies a verified excerpt inside the original authorized manuscript. */
export interface AuditCitation {
  section_id: string;
  start: number;
  end: number;
}
