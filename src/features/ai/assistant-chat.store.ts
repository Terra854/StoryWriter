/**
 * Owns client-side state transitions for Assistant chat. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { responseEvidence } from '../search/story-memory.types';
import type { WorkspaceEntityLink, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import {
  buildPinnedContextCandidates,
  mergePinnedAndAutomaticContextCandidates,
} from '../context/pin-context-entries.store';
import {
  automaticSuggestionCandidates,
  buildAutomaticContextSuggestions,
} from '../context/automatic-context-suggestions.store';
import type { PinContextCandidate } from '../context/pin-context-entries.types';
import type {
  AssistantActiveDocumentInput,
  AssistantAlternative,
  AssistantCreativeRequest,
  AssistantChatInput,
  AssistantChatMessage,
  AssistantChatResponse,
  AssistantConversationTurnInput,
  AssistantDecomposedRewriteTrace,
  AssistantRetryAction,
} from './assistant-chat.types';
import type { AssistantChatStagedEdit } from './assistant-chat-staged-edits.types';

/**
 * Stores the MAX ASSISTANT HISTORY TURNS value used by the Assistant chat workflow.
 */
const MAX_ASSISTANT_HISTORY_TURNS = 12;

/**
 * Performs the assistant Chat Can Ask operation used by the Assistant chat workflow.
 */
export function assistantChatCanAsk(
  activeDocument: AssistantActiveDocumentInput | null | undefined,
  question: string,
): boolean {
  return !!activeDocument && !!activeDocument.document_id && question.trim().length > 0;
}

/**
 * Performs the build Assistant Chat Input operation used by the Assistant chat workflow.
 */
export function buildAssistantChatInput(
  activeDocument: AssistantActiveDocumentInput,
  question: string,
): AssistantChatInput {
  return {
    storyId: activeDocument.story_id,
    documentId: activeDocument.document_id,
    question: question.trim(),
    samplingMode: 'drafting',
    loadedDocument: {
      storyId: activeDocument.story_id,
      documentId: activeDocument.document_id,
      title: activeDocument.title,
      content: activeDocument.content,
      wordCount: activeDocument.word_count,
      sceneCount: activeDocument.scene_count,
    },
  };
}

/**
 * Performs the build Assistant Automatic Context Candidates operation used by the Assistant
 * chat workflow.
 */
export function buildAssistantAutomaticContextCandidates(
  manuscript: string,
  question: string,
  entries: WorkspaceWorldEntry[],
  ignoredEntryIds: string[] = [],
  links: WorkspaceEntityLink[] = [],
  selectionText = '',
): PinContextCandidate[] {
  return automaticSuggestionCandidates(
    buildAutomaticContextSuggestions({
      entries,
      activeText: manuscript,
      question,
      ignoredEntryIds,
      links,
      selectionText,
    }),
  );
}

/**
 * Performs the merge Assistant Context Candidates operation used by the Assistant chat
 * workflow.
 */
export function mergeAssistantContextCandidates(
  entries: WorkspaceWorldEntry[],
  automaticCandidates: PinContextCandidate[],
): PinContextCandidate[] {
  return mergePinnedAndAutomaticContextCandidates(entries, automaticCandidates);
}

/**
 * Performs the build Assistant Context Candidates operation used by the Assistant chat
 * workflow.
 */
export function buildAssistantContextCandidates(
  manuscript: string,
  question: string,
  entries: WorkspaceWorldEntry[],
  ignoredEntryIds: string[] = [],
  links: WorkspaceEntityLink[] = [],
  selectionText = '',
): PinContextCandidate[] {
  return mergeAssistantContextCandidates(
    entries,
    buildAssistantAutomaticContextCandidates(
      manuscript,
      question,
      entries,
      ignoredEntryIds,
      links,
      selectionText,
    ),
  );
}

/**
 * Performs the assistant Messages After Response operation used by the Assistant chat
 * workflow.
 */
export function assistantMessagesAfterResponse(
  currentMessages: AssistantChatMessage[],
  question: string,
  response: AssistantChatResponse,
): AssistantChatMessage[] {
  return assistantMessagesWithAssistant(
    assistantMessagesWithUser(currentMessages, question),
    response,
  );
}

/**
 * Performs the assistant Messages With User operation used by the Assistant chat workflow.
 */
export function assistantMessagesWithUser(
  currentMessages: AssistantChatMessage[],
  question: string,
): AssistantChatMessage[] {
  return [
    ...currentMessages,
    {
      id: `user_${Date.now()}`,
      role: 'user',
      // The optimistic bubble is private until this exact attempt receives a complete reply.
      incomplete: true,
      text: question.trim(),
      created_at: new Date().toISOString(),
    },
  ];
}

/**
 * Performs the assistant Messages With Assistant operation used by the Assistant chat
 * workflow.
 */
export function assistantMessagesWithAssistant(
  currentMessages: AssistantChatMessage[],
  response: AssistantChatResponse,
  intent?: Omit<AssistantCreativeRequest, 'reuse'>,
  requiresAttachment = false,
): AssistantChatMessage[] {
  // Only the locally classified list can become dismissible editorial advice.
  const concerns = response.parsed_response?.metadata?.validation_concerns;
  const reviewAdvice = Array.isArray(concerns)
    ? concerns.filter((item): item is string => typeof item === 'string' && !!item.trim())
    : [];
  const message = response.assistant_message;
  const evidence = responseEvidence(response.parsed_response?.metadata?.evidence);
  const complete = isCompleteReply(response);
  // Never promote earlier failed or stopped attempts when a retry eventually succeeds.
  const paired = currentMessages.map((turn, index) =>
    complete && index === currentMessages.length - 1 && turn.role === 'user' && turn.incomplete
      ? { ...turn, incomplete: false }
      : turn,
  );
  return [
    ...paired,
    {
      ...message,
      ...(intent ? { intent } : {}),
      ...(requiresAttachment ? { requiresAttachment } : {}),
      ...(!complete ? { incomplete: true } : {}),
      ...(intent?.action === 'explore' ? { alternatives: validatedAlternatives(response) } : {}),
      ...(reviewAdvice.length ? { reviewAdvice } : {}),
      ...(evidence.length ? { evidence } : {}),
    },
  ];
}

/**
 * Performs the assistant Messages With Error operation used by the Assistant chat workflow.
 */
export function assistantMessagesWithError(
  currentMessages: AssistantChatMessage[],
  error: unknown,
  retry?: AssistantRetryAction | null,
): AssistantChatMessage[] {
  return [...currentMessages, assistantErrorMessage(error, retry)];
}

/**
 * Performs the assistant Error Message operation used by the Assistant chat workflow.
 */
export function assistantErrorMessage(
  error: unknown,
  retry?: AssistantRetryAction | null,
): AssistantChatMessage {
  const message = normalizeAssistantError(error);
  return {
    id: `assistant_error_${Date.now()}_${Math.random().toString(36).slice(2)}`,
    role: 'assistant',
    kind: 'error',
    text: `Operation failed.\n\n${message}`,
    created_at: new Date().toISOString(),
    retry: retry ?? null,
  };
}

/** Apply the same completion boundary to visible suggestions and future history. */
function isCompleteReply(response: AssistantChatResponse): boolean {
  const message = response.assistant_message;
  return (
    response.parsed_response?.status === 'success' &&
    !response.parsed_response.errors?.length &&
    message?.role === 'assistant' &&
    message.kind !== 'error' &&
    !message.incomplete
  );
}

/** Only a complete model response may create a new review. */
export function assistantStagedEditFromResponse(
  response: AssistantChatResponse | null | undefined,
): AssistantChatStagedEdit | null {
  // A plausible hunk from an incomplete stream must never reach editor decorations.
  return response && isCompleteReply(response) ? (response.staged_edit ?? null) : null;
}

/**
 * Performs the assistant Decomposed Rewrite From Response operation used by the Assistant chat
 * workflow.
 */
export function assistantDecomposedRewriteFromResponse(
  response: AssistantChatResponse | null | undefined,
): AssistantDecomposedRewriteTrace | null {
  return response?.decomposed_rewrite ?? null;
}

/**
 * Performs the assistant Conversation Turns For Request operation used by the Assistant chat
 * workflow.
 */
export function assistantConversationTurnsForRequest(
  messages: AssistantChatMessage[],
): AssistantConversationTurnInput[] {
  return (
    messages
      .filter((message) => message.role === 'user' || message.role === 'assistant')
      // Explicit excerpt follow-ups, selection advice and provisional ideas stay out of
      // automatic history even when a later request authorizes whole-project research.
      .filter(
        (message) =>
          message.kind !== 'error' &&
          !message.requiresAttachment &&
          !message.incomplete &&
          message.intent?.action !== 'explore',
      )
      .filter((message) => message.text.trim().length > 0)
      .slice(-MAX_ASSISTANT_HISTORY_TURNS)
      .map((message) => ({
        role: message.role,
        text: message.text.trim(),
      }))
  );
}

/**
 * Performs the assistant Conversation Key operation used by the Assistant chat workflow.
 */
export function assistantConversationKey(
  projectPath: string | null | undefined,
  activeDocument: AssistantActiveDocumentInput | null | undefined,
): string | null {
  if (!projectPath || !activeDocument?.story_id || !activeDocument?.document_id) {
    return null;
  }

  return `${projectPath}::${activeDocument.story_id}::${activeDocument.document_id}`;
}

/**
 * Performs the build Pinned Assistant Context operation used by the Assistant chat workflow.
 */
export function buildPinnedAssistantContext(entries: WorkspaceWorldEntry[]): PinContextCandidate[] {
  return buildPinnedContextCandidates(entries);
}

/**
 * Performs the normalize Assistant Error operation used by the Assistant chat workflow.
 */
function normalizeAssistantError(error: unknown): string {
  if (error instanceof Error && error.message.trim()) return error.message.trim();
  const text = String(error).trim();
  return text.startsWith('Error: ') ? text.slice('Error: '.length).trim() : text;
}

/** Copy the native comparison fields only. Plain answers remain readable as prose. */
function validatedAlternatives(response: AssistantChatResponse): AssistantAlternative[] {
  const items = response.parsed_response?.metadata?.alternatives;
  if (
    response.parsed_response?.status !== 'success' ||
    !Array.isArray(items) ||
    items.length < 2 ||
    items.length > 4
  )
    return [];
  const choices: AssistantAlternative[] = [];
  for (const item of items) {
    if (!item || typeof item !== 'object') return [];
    const { title, idea, tradeoff } = item;
    if (![title, idea, tradeoff].every((field) => typeof field === 'string' && field.trim()))
      return [];
    choices.push({ ordinal: choices.length + 1, title, idea, tradeoff });
  }
  return choices;
}
