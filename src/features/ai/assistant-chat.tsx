/**
 * Renders the Assistant chat interface for the ai feature. Components here translate props and
 * store state into author-facing controls.
 */
import { useEffect, useRef, useState, type ReactNode } from 'react';

import {
  CreativeControls,
  CreativeAnswer,
  type ComposerAction,
  type ReuseSource,
} from './assistant-creative';
import { SourceEvidence } from '../search/source-evidence';
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { PinContextCandidate } from '../context/pin-context-entries.types';
import {
  assistantChatCanAsk,
  assistantDecomposedRewriteFromResponse,
  assistantMessagesWithError,
  assistantMessagesWithAssistant,
  assistantMessagesWithUser,
  assistantStagedEditFromResponse,
} from './assistant-chat.store';
import { listenForAssistantChatProgress } from './assistant-chat.api';
import { AiPreviewCancelled, AiOperationStopped, type AiProgress } from './ai-operation';
import { ContextSelectionTransparencyView } from './context-selection-transparency';
import { ContextBudgetAwarenessView } from '../context/context-budget-awareness';
import type {
  AssistantActiveDocumentInput,
  AssistantCreativeRequest,
  AssistantChatMessage,
  AssistantChatProgressEvent,
  AssistantChatResponse,
  AssistantDecomposedRewriteTrace,
  AssistantRetryAction,
  AssistantRetrievalStep,
} from './assistant-chat.types';
import type { AssistantChatStagedEdit } from './assistant-chat-staged-edits.types';
import { reviewOutcome } from './inline-suggestion-review.progress';
import type { ContextAssemblyPlan } from './context-assembly-from-worldbuilding.types';
import type { ContextBudgetAwarenessResult } from '../context/context-budget-awareness.types';
import type { ModelProfile } from './model-connection-profiles.types';
import { modelProfileIsUsable } from './model-connection-profiles.store';

/**
 * Describes the Assistant Chat View Props shape used by the Assistant chat workflow.
 */
interface AssistantChatViewProps {
  selectionAttached?: boolean;
  creativeTools?: ReactNode;
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  activeDocument: AssistantActiveDocumentInput | null;
  contextCandidates: PinContextCandidate[];
  messages: AssistantChatMessage[];
  contextPlan?: ContextAssemblyPlan | null;
  contextBudget?: ContextBudgetAwarenessResult | null;
  retrievalSteps?: AssistantRetrievalStep[];
  decomposedRewrite?: AssistantDecomposedRewriteTrace | null;
  progressEvents?: Array<AssistantChatProgressEvent & { receivedAtMs?: number }>;
  externalProgressEvents?: Array<AssistantChatProgressEvent & { receivedAtMs?: number }>;
  nativeProgressListener?: boolean;
  operationProgress?: AiProgress;
  loading?: boolean;
  error?: string | null;
  draftQuestion?: string;
  draftQuestionRevision?: number;
  focusComposerRevision?: number;
  stagedEditsByMessageKey?: Record<string, AssistantChatStagedEdit>;
  modelProfiles?: ModelProfile[] | null;
  selectedModelProfileId?: string | null;
  onSelectedModelProfileChange?: (profileId: string | null) => void;
  onAsk: (
    question: string,
    priorMessages: AssistantChatMessage[],
    modelProfileId?: string | null,
    creative?: AssistantCreativeRequest,
  ) => Promise<AssistantChatResponse | null | undefined>;
  onMessagesChange?: (messages: AssistantChatMessage[]) => void;
  onContextDetailsChange?: (
    contextPlan: ContextAssemblyPlan | null,
    retrievalSteps: AssistantRetrievalStep[],
  ) => void;
  onDecomposedRewriteChange?: (trace: AssistantDecomposedRewriteTrace | null) => void;
  onProgressEventsChange?: (
    progressEvents: Array<AssistantChatProgressEvent & { receivedAtMs?: number }>,
  ) => void;
  onStagedEditProposal?: (
    proposal: AssistantChatStagedEdit,
    sourceDocument?: { story_id: string; document_id: string } | null,
  ) => void;
  onStagedEditsChange?: (stagedEditsByMessageKey: Record<string, AssistantChatStagedEdit>) => void;
  onStopRequest?: () => void;
  onRetryOperation?: (retry: AssistantRetryAction) => void;
}

/**
 * Describes the Assistant Composer Element shape used by the Assistant chat workflow.
 */
interface AssistantComposerElement {
  focus: () => void;
  value: string;
  setSelectionRange: (selectionStart: number, selectionEnd: number) => void;
}

/**
 * Names the Assistant Progress List Item contract so related code can share one typed shape.
 */
type AssistantProgressListItem = AssistantChatProgressEvent & {
  receivedAtMs: number;
};

/**
 * Renders or coordinates assistant Now Ms for the Assistant chat UI flow.
 */
function assistantNowMs(): number {
  return Date.now();
}

/**
 * Renders or coordinates Assistant Chat View for the Assistant chat UI flow.
 */
export function AssistantChatView({
  selectionAttached = false,
  creativeTools,
  onOpenCitation,
  activeDocument,
  contextCandidates,
  messages,
  contextPlan = null,
  contextBudget = null,
  retrievalSteps = [],
  decomposedRewrite = null,
  progressEvents = [],
  externalProgressEvents = [],
  nativeProgressListener = true,
  operationProgress,
  loading = false,
  error = null,
  draftQuestion = '',
  draftQuestionRevision = 0,
  focusComposerRevision = 0,
  stagedEditsByMessageKey: controlledStagedEditsByMessageKey,
  modelProfiles = null,
  selectedModelProfileId = null,
  onSelectedModelProfileChange,
  onAsk,
  onMessagesChange,
  onContextDetailsChange,
  onDecomposedRewriteChange,
  onProgressEventsChange,
  onStagedEditProposal,
  onStagedEditsChange,
  onStopRequest,
  onRetryOperation,
}: AssistantChatViewProps) {
  const [action, setAction] = useState<ComposerAction>('general');
  const [focus, setFocus] = useState<AssistantCreativeRequest['focus']>('general');
  const [reuseSource, setReuseSource] = useState<ReuseSource>();
  const [question, setQuestion] = useState('');
  const [uncontrolledMessages, setUncontrolledMessages] =
    useState<AssistantChatMessage[]>(messages);
  const [uncontrolledContextPlan, setUncontrolledContextPlan] =
    useState<ContextAssemblyPlan | null>(contextPlan);
  const [uncontrolledRetrievalSteps, setUncontrolledRetrievalSteps] =
    useState<AssistantRetrievalStep[]>(retrievalSteps);
  const [uncontrolledDecomposedRewrite, setUncontrolledDecomposedRewrite] =
    useState<AssistantDecomposedRewriteTrace | null>(decomposedRewrite);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const [clearConfirmOpen, setClearConfirmOpen] = useState(false);
  const [modelMenuOpen, setModelMenuOpen] = useState(false);
  const [progressItems, setProgressItems] = useState<AssistantProgressListItem[]>([]);
  const [progressNowMs, setProgressNowMs] = useState(0);
  const [uncontrolledStagedEditsByMessageKey, setUncontrolledStagedEditsByMessageKey] = useState<
    Record<string, AssistantChatStagedEdit>
  >({});
  const visibleMessages = onMessagesChange ? messages : uncontrolledMessages;
  // Object identity binds the selected excerpt to this exact answer and conversation.
  // Replacing a message or dismissing an option invalidates it.
  const reuse =
    !selectionAttached && reuseSource && visibleMessages.includes(reuseSource.message)
      ? reuseSource
      : undefined;
  const visibleContextPlan = onContextDetailsChange ? contextPlan : uncontrolledContextPlan;
  const visibleRetrievalSteps = onContextDetailsChange
    ? retrievalSteps
    : uncontrolledRetrievalSteps;
  const visibleDecomposedRewrite = onDecomposedRewriteChange
    ? decomposedRewrite
    : uncontrolledDecomposedRewrite;
  const visibleStagedEditsByMessageKey = onStagedEditsChange
    ? (controlledStagedEditsByMessageKey ?? {})
    : uncontrolledStagedEditsByMessageKey;
  const hasChatState =
    visibleMessages.length > 0 ||
    !!visibleContextPlan ||
    visibleRetrievalSteps.length > 0 ||
    !!visibleDecomposedRewrite;
  const messagesRef = useRef<HTMLDivElement | null>(null);
  const composerRef = useRef<AssistantComposerElement | null>(null);
  const previousMessageCountRef = useRef(visibleMessages.length);
  const lastDraftQuestionRevisionRef = useRef<number | null>(null);
  const lastFocusComposerRevisionRef = useRef<number | null>(null);
  const activeRequestIdRef = useRef<number | null>(null);
  const stoppedRequestIdsRef = useRef(new Set<number>());
  const requestSequenceRef = useRef(0);
  const mountedRef = useRef(true);
  const isProcessing = loading || localLoading || !!operationProgress;
  const externalProgressItems = externalProgressEvents.map((event) => ({
    ...event,
    receivedAtMs: event.receivedAtMs ?? progressNowMs,
  }));
  const controlledProgressItems = progressEvents.map((event) => ({
    ...event,
    receivedAtMs: event.receivedAtMs ?? progressNowMs,
  }));
  const visibleProgressItems = [
    ...progressItems,
    ...controlledProgressItems,
    ...externalProgressItems,
  ].slice(-12);
  const hasExternalRunningProgress = externalProgressItems.some(
    (event) => event.status === 'running',
  );
  const showProgress = isProcessing || hasExternalRunningProgress;
  const assistantModelProfiles = modelProfiles ?? [];
  const modelProfileSelectionRequired = modelProfiles !== null;
  const resolvedSelectedModelProfileId = selectedAssistantModelProfileId(
    assistantModelProfiles,
    selectedModelProfileId,
  );
  const selectedModelProfile =
    assistantModelProfiles.find((profile) => profile.id === resolvedSelectedModelProfileId) ?? null;
  const activeDocumentStoryId = activeDocument?.story_id ?? null;
  const activeDocumentDocumentId = activeDocument?.document_id ?? null;
  const canAsk =
    assistantChatCanAsk(activeDocument, question) &&
    !isProcessing &&
    (!modelProfileSelectionRequired || !!resolvedSelectedModelProfileId);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);

  useEffect(() => {
    if (!nativeProgressListener) return undefined;
    if (!activeDocumentStoryId || !activeDocumentDocumentId) return undefined;

    let cancelled = false;
    let unlisten: (() => void) | null = null;

    void listenForAssistantChatProgress((event) => {
      if (cancelled) return;
      if (event.story_id !== activeDocumentStoryId) return;
      if (event.document_id !== activeDocumentDocumentId) return;
      const item = { ...event, receivedAtMs: assistantNowMs() };
      setProgressItems((current) => mergeProgressItem(current, item));
    })
      .then((dispose) => {
        if (cancelled) {
          dispose();
          return;
        }
        unlisten = dispose;
      })
      .catch(() => {
        // Browser test runs and non-Tauri previews do not expose native progress events.
      });

    return () => {
      cancelled = true;
      if (unlisten) unlisten();
    };
  }, [activeDocumentDocumentId, activeDocumentStoryId, nativeProgressListener]);

  useEffect(() => {
    if (!isProcessing && !hasExternalRunningProgress) return undefined;
    const interval = window.setInterval(() => setProgressNowMs(assistantNowMs()), 1000);
    return () => window.clearInterval(interval);
  }, [hasExternalRunningProgress, isProcessing]);

  useEffect(() => {
    if (!modelProfileSelectionRequired) return;
    if (resolvedSelectedModelProfileId === selectedModelProfileId) return;
    onSelectedModelProfileChange?.(resolvedSelectedModelProfileId);
  }, [
    modelProfileSelectionRequired,
    onSelectedModelProfileChange,
    resolvedSelectedModelProfileId,
    selectedModelProfileId,
  ]);

  useEffect(() => {
    const previousMessageCount = previousMessageCountRef.current;
    previousMessageCountRef.current = visibleMessages.length;
    if (visibleMessages.length <= previousMessageCount) return;

    const messageList = messagesRef.current;
    if (!messageList) return;
    if (typeof messageList.scrollTo === 'function') {
      messageList.scrollTo({
        top: messageList.scrollHeight,
        behavior: 'smooth',
      });
    } else {
      messageList.scrollTop = messageList.scrollHeight;
    }
  }, [visibleMessages.length]);

  useEffect(() => {
    if (!draftQuestionRevision || lastDraftQuestionRevisionRef.current === draftQuestionRevision) {
      return;
    }
    lastDraftQuestionRevisionRef.current = draftQuestionRevision;
    setQuestion(draftQuestion);
    const composer = composerRef.current;
    if (!composer) return;
    composer.focus();
    window.setTimeout(() => {
      const end = composer.value.length;
      composer.setSelectionRange(end, end);
    }, 0);
  }, [draftQuestion, draftQuestionRevision]);

  useEffect(() => {
    if (!focusComposerRevision || lastFocusComposerRevisionRef.current === focusComposerRevision) {
      return;
    }
    lastFocusComposerRevisionRef.current = focusComposerRevision;
    composerRef.current?.focus();
  }, [focusComposerRevision]);

  const applyLocalMessages = (nextMessages: AssistantChatMessage[]) => {
    if (onMessagesChange) {
      onMessagesChange(nextMessages);
    } else {
      setUncontrolledMessages(nextMessages);
    }
  };

  const applyContextDetails = (
    nextContextPlan: ContextAssemblyPlan | null,
    nextRetrievalSteps: AssistantRetrievalStep[],
  ) => {
    if (onContextDetailsChange) {
      onContextDetailsChange(nextContextPlan, nextRetrievalSteps);
    } else {
      setUncontrolledContextPlan(nextContextPlan);
      setUncontrolledRetrievalSteps(nextRetrievalSteps);
    }
  };

  const applyDecomposedRewrite = (trace: AssistantDecomposedRewriteTrace | null) => {
    if (onDecomposedRewriteChange) {
      onDecomposedRewriteChange(trace);
    } else if (mountedRef.current) {
      setUncontrolledDecomposedRewrite(trace);
    }
  };

  const applyProgressEvents = (
    nextProgressEvents: Array<AssistantChatProgressEvent & { receivedAtMs?: number }>,
  ) => {
    if (onProgressEventsChange) {
      onProgressEventsChange(nextProgressEvents);
    } else if (mountedRef.current) {
      setProgressItems(nextProgressEvents as AssistantProgressListItem[]);
    }
  };

  const applyStagedEdits = (
    nextStagedEditsByMessageKey: Record<string, AssistantChatStagedEdit>,
  ) => {
    if (onStagedEditsChange) {
      onStagedEditsChange(nextStagedEditsByMessageKey);
    } else if (mountedRef.current) {
      setUncontrolledStagedEditsByMessageKey(nextStagedEditsByMessageKey);
    }
  };

  const clearChat = () => {
    setReuseSource(undefined);
    applyLocalMessages([]);
    applyContextDetails(null, []);
    applyDecomposedRewrite(null);
    applyProgressEvents([]);
    applyStagedEdits({});
    setQuestion('');
    if (mountedRef.current) {
      setLocalError(null);
      setClearConfirmOpen(false);
    }
  };

  const stopAssistant = () => {
    if (activeRequestIdRef.current !== null) {
      stoppedRequestIdsRef.current.add(activeRequestIdRef.current);
    }
    onStopRequest?.();
    if (mountedRef.current) {
      setLocalLoading(false);
      setLocalError(null);
      const stopProgress = (
        current: Array<AssistantChatProgressEvent & { receivedAtMs?: number }>,
      ) =>
        current.map((item, index) =>
          index === current.length - 1 && item.status === 'running'
            ? {
                ...item,
                status: 'completed',
                detail: 'Stopped by user.',
                receivedAtMs: assistantNowMs(),
              }
            : item,
        );
      if (onProgressEventsChange) {
        onProgressEventsChange(stopProgress(progressEvents));
      } else {
        setProgressItems((current) => stopProgress(current) as AssistantProgressListItem[]);
      }
    }
  };

  const submitQuestion = async (
    rawQuestion: string,
    priorMessagesForRequest: AssistantChatMessage[],
    retryExcludeMessageIds: string[] = [],
    creative?: AssistantCreativeRequest,
    fromComposer = false,
  ) => {
    if (!activeDocument || isProcessing) return;
    if (modelProfileSelectionRequired && !resolvedSelectedModelProfileId) return;
    const nextQuestion = rawQuestion.trim();
    if (!nextQuestion) return;
    const requestId = requestSequenceRef.current + 1;
    requestSequenceRef.current = requestId;
    activeRequestIdRef.current = requestId;
    const messagesWithUser = assistantMessagesWithUser(visibleMessages, nextQuestion);
    const failedUserMessage = messagesWithUser[messagesWithUser.length - 1];
    const intent = creative && { action: creative.action, focus: creative.focus };
    const adviceOnly =
      selectionAttached || intent?.action === 'ask' || intent?.action === 'explore';
    const requiresAttachment = selectionAttached || !!creative?.reuse;
    // Keep intent for safe regeneration, without caching prior text or passage offsets.
    if (intent) failedUserMessage.intent = intent;
    if (requiresAttachment) failedUserMessage.requiresAttachment = true;
    if (mountedRef.current) {
      setLocalLoading(true);
      setLocalError(null);
      applyProgressEvents([]);
      setProgressNowMs(assistantNowMs());
    }
    // Retrying an earlier turn must leave an unrelated draft in the composer.
    if (fromComposer) setQuestion('');
    applyLocalMessages(messagesWithUser);
    try {
      const response = creative
        ? await onAsk(
            nextQuestion,
            requiresAttachment ? [] : priorMessagesForRequest,
            resolvedSelectedModelProfileId,
            creative,
          )
        : await onAsk(nextQuestion, priorMessagesForRequest, resolvedSelectedModelProfileId);
      if (activeRequestIdRef.current !== requestId || stoppedRequestIdsRef.current.has(requestId)) {
        return;
      }
      if (response) {
        if (mountedRef.current) setReuseSource(undefined);
        const stagedEdit = adviceOnly ? null : assistantStagedEditFromResponse(response);
        if (stagedEdit) {
          applyStagedEdits({
            ...visibleStagedEditsByMessageKey,
            [assistantMessageStagedEditKey(response.assistant_message, messagesWithUser.length)]:
              stagedEdit,
          });
          onStagedEditProposal?.(
            stagedEdit,
            response.prepared_request?.active_document ?? activeDocument ?? null,
          );
        }
        applyLocalMessages(
          assistantMessagesWithAssistant(messagesWithUser, response, intent, requiresAttachment),
        );
        applyContextDetails(
          response.prepared_request?.context_plan ?? null,
          response.retrieval_steps ?? [],
        );
        applyDecomposedRewrite(
          adviceOnly ? null : assistantDecomposedRewriteFromResponse(response),
        );
      }
    } catch (err) {
      if (activeRequestIdRef.current !== requestId || stoppedRequestIdsRef.current.has(requestId)) {
        return;
      }
      if (err instanceof AiOperationStopped) return;
      if (err instanceof AiPreviewCancelled) {
        // The unsent question stays editable and cannot become conversation history.
        applyLocalMessages(visibleMessages);
        if (mountedRef.current) {
          setQuestion((current) => current || nextQuestion);
          composerRef.current?.focus();
        }
        return;
      }
      // A retry cannot silently replace a removed attachment with the whole chapter.
      if (requiresAttachment && mountedRef.current) setQuestion((current) => current || nextQuestion);
      const failedMessages = assistantMessagesWithError(
        messagesWithUser,
        err,
        requiresAttachment
          ? null
          : {
              kind: 'chat',
              ...(intent ? { intent } : {}),
              question: nextQuestion,
              excludeMessageIds: [...retryExcludeMessageIds, failedUserMessage.id],
            },
      );
      applyLocalMessages(failedMessages);
      if (mountedRef.current) setLocalError(null);
    } finally {
      if (activeRequestIdRef.current === requestId) {
        activeRequestIdRef.current = null;
        stoppedRequestIdsRef.current.delete(requestId);
        if (mountedRef.current) setLocalLoading(false);
      }
    }
  };

  const submit = async () => {
    if (!canAsk) return;
    const creative: AssistantCreativeRequest | undefined = selectionAttached
      ? { action: 'ask', focus: 'general' }
      : action === 'general'
        ? undefined
        : { action, focus, ...(reuse ? { reuse: reuse.excerpt } : {}) };
    await submitQuestion(question, visibleMessages, [], creative, true);
  };

  const retryAssistantMessage = (message: AssistantChatMessage) => {
    const retry = message.retry;
    if (!retry || isProcessing) return;
    if (retry.kind === 'chat' && retry.question) {
      const excludedIds = new Set([...(retry.excludeMessageIds ?? []), message.id]);
      void submitQuestion(
        retry.question,
        visibleMessages.filter((candidate) => !excludedIds.has(candidate.id)),
        Array.from(excludedIds),
        retry.intent,
      );
      return;
    }

    onRetryOperation?.(retry);
  };

  const includedCount = visibleContextPlan?.included.length ?? 0;
  const requestedCount = visibleRetrievalSteps
    .flatMap((step) => step.requested_documents)
    .filter(
      (document) => document.resolution === 'added' || document.resolution === 'already_in_context',
    ).length;
  const fallbackPinnedCount = contextCandidates.filter(
    (candidate) => candidate.source === 'pinned',
  ).length;
  const fallbackAutomaticCount = contextCandidates.filter(
    (candidate) => candidate.source === 'automatic',
  ).length;
  const primaryContextLabel = visibleContextPlan
    ? `${includedCount} included`
    : `${fallbackPinnedCount} pinned`;
  const secondaryContextLabel = visibleContextPlan
    ? `${requestedCount} requested`
    : `${fallbackAutomaticCount} automatic`;

  return (
    <aside className="assistant-chat-panel context" aria-label="Context panel">
      <div className="ctx-head">
        <div>
          <h3>Assistant</h3>
          <div className="ctx-sub">{activeDocument?.title ?? 'No manuscript open'}</div>
        </div>
        <button
          type="button"
          className="btn-ghost assistant-clear-chat"
          disabled={!hasChatState || isProcessing}
          onClick={() => setClearConfirmOpen(true)}
        >
          Clear
        </button>
      </div>
      <div className="ctx-body assistant-chat-body">
        <div className="assistant-context-strip">
          <span>{primaryContextLabel}</span>
          <span>{secondaryContextLabel}</span>
        </div>
        <ContextBudgetAwarenessView budget={contextBudget} />
        <ContextSelectionTransparencyView plan={visibleContextPlan} />
        <AssistantRetrievalStepsView steps={visibleRetrievalSteps} />
        <AssistantDecomposedRewriteView trace={visibleDecomposedRewrite} />

        <div ref={messagesRef} className="assistant-messages" data-testid="assistant-chat-messages">
          {visibleMessages.length === 0 && !showProgress ? (
            <div className="assistant-empty">No messages yet.</div>
          ) : (
            visibleMessages.map((message, index) => {
              const stagedEditKey = assistantMessageStagedEditKey(message, index);
              const stagedEdit = visibleStagedEditsByMessageKey[stagedEditKey];
              const original = visibleMessages[index - 1];
              return (
                <div
                  key={stagedEditKey}
                  className={`assistant-message ${message.role}${message.kind === 'error' ? ' error' : ''}`}
                >
                  <span>{message.role}</span>
                  <p>{message.text}</p>
                  {message.role === 'assistant' && (
                    <SourceEvidence evidence={message.evidence} onOpenCitation={onOpenCitation} />
                  )}
                  {!!message.reviewAdvice?.length && (
                    <section aria-label="Optional editorial advice">
                      {message.reviewAdvice.map((advice, i) => (
                        <p key={i}>{advice}</p>
                      ))}
                      <button
                        type="button"
                        className="assistant-error-retry"
                        onClick={() => {
                          applyLocalMessages(
                            visibleMessages.map((item, i) =>
                              i === index ? { ...item, reviewAdvice: [] } : item,
                            ),
                          );
                        }}
                      >
                        Dismiss advice
                      </button>
                    </section>
                  )}
                  {message.role === 'assistant' && stagedEdit && (
                    <AssistantStagedEditSummary
                      proposal={stagedEdit}
                      onView={onStagedEditProposal}
                    />
                  )}
                  {message.role === 'assistant' && !stagedEdit && !selectionAttached && (
                    <CreativeAnswer
                      message={message}
                      disabled={isProcessing}
                      onReuse={(source) => {
                        setReuseSource(source);
                        if (action === 'general') setAction('ask');
                        composerRef.current?.focus();
                      }}
                      onDismiss={(ordinal) => {
                        // Preserve the other option numbers, including an independently attached option.
                        const next = {
                          ...message,
                          alternatives: message.alternatives?.filter(
                            (item) => item.ordinal !== ordinal,
                          ),
                        };
                        if (reuse?.message === message)
                          setReuseSource(
                            reuse.ordinal === ordinal ? undefined : { ...reuse, message: next },
                          );
                        applyLocalMessages(
                          visibleMessages.map((item, i) => (i === index ? next : item)),
                        );
                      }}
                    />
                  )}
                  {message.role === 'user' && message.incomplete && !isProcessing && (
                    <small>Unanswered · excluded from future chat context</small>
                  )}
                  {message.kind === 'error' && message.retry && !selectionAttached && !reuse && (
                    <button
                      type="button"
                      className="assistant-error-retry"
                      disabled={isProcessing}
                      onClick={() => retryAssistantMessage(message)}
                    >
                      Retry
                    </button>
                  )}
                  {message.role === 'assistant' &&
                    message.kind !== 'error' &&
                    original?.role === 'user' &&
                    !original.requiresAttachment &&
                    !selectionAttached &&
                    !reuse &&
                    (!stagedEdit || stagedEdit.workflow === 'assistant_chat') && (
                      <button
                        type="button"
                        className="assistant-error-retry"
                        disabled={isProcessing}
                        onClick={() =>
                          void submitQuestion(
                            original.text,
                            visibleMessages.slice(0, index - 1),
                            [],
                            original.intent,
                          )
                        }
                      >
                        Regenerate
                      </button>
                    )}
                </div>
              );
            })
          )}
          {operationProgress?.text && (
            <div className="assistant-message assistant" aria-live="off">
              <span>Draft response · incomplete</span>
              <p>{operationProgress.text}</p>
            </div>
          )}
          {operationProgress?.warning && <div role="alert">{operationProgress.warning}</div>}
          {showProgress && (
            <div
              className="assistant-message assistant assistant-processing"
              role="status"
              aria-live="polite"
            >
              <span>Assistant</span>
              <div className="assistant-processing-row">
                <i aria-hidden="true" />
                <i aria-hidden="true" />
                <i aria-hidden="true" />
                <p>
                  {operationProgress?.phase ??
                    assistantProgressTaskTitle(
                      visibleProgressItems[visibleProgressItems.length - 1],
                    ) ??
                    'Thinking through the current context...'}
                </p>
              </div>
              {!!operationProgress?.attempt && (
                <small>
                  Attempt {operationProgress.attempt}
                  {operationProgress.maxSends ? ' · Limit ' + operationProgress.maxSends : ''}
                </small>
              )}
              {(!operationProgress || visibleProgressItems.length > 0) && (
                <AssistantProgressView events={visibleProgressItems} nowMs={progressNowMs} />
              )}
            </div>
          )}
        </div>

        {(error || localError) && <div className="world-entry-error">{error || localError}</div>}

        <div className="assistant-chat-composer">
          {modelProfileSelectionRequired && (
            <AssistantModelPicker
              profiles={assistantModelProfiles}
              selectedProfile={selectedModelProfile}
              open={modelMenuOpen}
              disabled={isProcessing}
              onToggle={() => setModelMenuOpen((current) => !current)}
              onClose={() => setModelMenuOpen(false)}
              onSelect={(profileId) => {
                onSelectedModelProfileChange?.(profileId);
                setModelMenuOpen(false);
              }}
            />
          )}
          <CreativeControls
            action={action}
            focus={focus}
            disabled={isProcessing}
            selectionAttached={selectionAttached}
            reuse={reuse}
            onAction={(next) => {
              setAction(next);
              if (next === 'general') setReuseSource(undefined);
            }}
            onFocus={setFocus}
            onRemove={() => setReuseSource(undefined)}
          />
          {creativeTools}
          <textarea
            aria-label="Ask assistant"
            ref={(element) => {
              composerRef.current = element;
            }}
            value={question}
            onChange={(event) => setQuestion(event.target.value)}
            rows={4}
          />
          <button
            type="button"
            className={isProcessing ? 'btn-danger assistant-stop-button' : 'btn-primary'}
            disabled={!isProcessing && !canAsk}
            onClick={isProcessing ? stopAssistant : submit}
          >
            {isProcessing
              ? 'Stop'
              : selectionAttached
                ? 'Ask'
                : action === 'explore'
                  ? 'Explore'
                  : action === 'revise'
                    ? 'Revise'
                    : 'Ask'}
          </button>
        </div>
      </div>
      {clearConfirmOpen && (
        <div className="modal-backdrop">
          <section
            className="modal assistant-clear-confirm-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="assistant-clear-confirm-title"
          >
            <div className="modal-head">
              <h2 id="assistant-clear-confirm-title">Clear assistant chat?</h2>
            </div>
            <div className="modal-body">
              <p className="delete-confirm-message">
                This clears the visible assistant conversation and context details for this
                document.
              </p>
            </div>
            <div className="modal-foot">
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setClearConfirmOpen(false)}
              >
                Cancel
              </button>
              <button type="button" className="btn-danger" onClick={clearChat}>
                Clear chat
              </button>
            </div>
          </section>
        </div>
      )}
    </aside>
  );
}

/**
 * Renders or coordinates Assistant Model Picker for the Assistant chat UI flow.
 */
function AssistantModelPicker({
  profiles,
  selectedProfile,
  open,
  disabled,
  onToggle,
  onClose,
  onSelect,
}: {
  profiles: ModelProfile[];
  selectedProfile: ModelProfile | null;
  open: boolean;
  disabled: boolean;
  onToggle: () => void;
  onClose: () => void;
  onSelect: (profileId: string) => void;
}) {
  const rootRef = useRef<HTMLDivElement | null>(null);
  const empty = profiles.length === 0;
  const label = selectedProfile
    ? `${selectedProfile.name} · ${selectedProfile.model_name}`
    : 'No model profile';

  useEffect(() => {
    if (!open) return;

    const closeOnOutsidePointer = (event: globalThis.Event) => {
      const target = event.target as globalThis.Node | null;
      if (target && rootRef.current?.contains(target)) return;
      onClose();
    };
    const closeOnEscape = (event: globalThis.Event) => {
      if ((event as { key?: string }).key === 'Escape') onClose();
    };

    document.addEventListener('pointerdown', closeOnOutsidePointer);
    document.addEventListener('keydown', closeOnEscape);
    return () => {
      document.removeEventListener('pointerdown', closeOnOutsidePointer);
      document.removeEventListener('keydown', closeOnEscape);
    };
  }, [onClose, open]);

  return (
    <div ref={rootRef} className="assistant-chat-model-picker">
      <button
        type="button"
        className="assistant-chat-model-button"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label="Assistant model profile"
        disabled={disabled || empty}
        onClick={onToggle}
      >
        <span>{label}</span>
        <i aria-hidden="true" />
      </button>
      {open && !empty && (
        <div
          className="assistant-chat-model-menu"
          role="listbox"
          aria-label="Assistant model profiles"
        >
          {profiles.map((profile) => {
            const selected = selectedProfile?.id === profile.id;
            return (
              <button
                key={profile.id}
                type="button"
                role="option"
                aria-selected={selected}
                className={selected ? 'selected' : ''}
                onClick={() => onSelect(profile.id)}
              >
                <strong>{profile.name}</strong>
                <span>{profile.model_name}</span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

/**
 * Renders or coordinates Assistant Staged Edit Summary for the Assistant chat UI flow.
 */
function AssistantStagedEditSummary({
  proposal,
  onView,
}: {
  proposal: AssistantChatStagedEdit & { [reviewOutcome]?: string };
  onView?: (proposal: AssistantChatStagedEdit) => void;
}) {
  // The message survives a completed decision or a reload, but the original action does not.
  if (proposal[reviewOutcome]) {
    return (
      <div className="assistant-staged-edit-summary">
        <strong>{proposal[reviewOutcome] === 'unavailable' ? 'Earlier draft' : 'Review complete'}</strong>
      </div>
    );
  }
  const hunkCount = proposal.hunks?.length ?? 0;
  const detailText =
    hunkCount > 1
      ? `${hunkCount} diffs · review or edit in the editor`
      : `${proposal.originalText.length} -> ${proposal.replacementText.length} chars · review or edit in the editor`;

  return (
    <div className="assistant-staged-edit-summary">
      <div>
        <strong>Changes ready</strong>
        <small>{detailText}</small>
      </div>
      <button type="button" onClick={() => onView?.(proposal)}>
        Review changes
      </button>
    </div>
  );
}

/**
 * Renders or coordinates assistant Message Staged Edit Key for the Assistant chat UI flow.
 */
function assistantMessageStagedEditKey(message: AssistantChatMessage, index: number): string {
  return `${message.id}-${message.created_at}-${index}`;
}

/**
 * Renders or coordinates selected Assistant Model Profile Id for the Assistant chat UI flow.
 */
function selectedAssistantModelProfileId(
  profiles: ModelProfile[],
  selectedProfileId: string | null | undefined,
): string | null {
  if (selectedProfileId && profiles.some((profile) => profile.id === selectedProfileId)) {
    return selectedProfileId;
  }
  return profiles.find(modelProfileIsUsable)?.id ?? profiles[0]?.id ?? null;
}

/**
 * Renders or coordinates merge Progress Item for the Assistant chat UI flow.
 */
function mergeProgressItem(
  current: AssistantProgressListItem[],
  next: AssistantProgressListItem,
): AssistantProgressListItem[] {
  const key = assistantProgressKey(next);
  const existingIndex = current.findIndex((item) => assistantProgressKey(item) === key);
  if (existingIndex < 0) return [...current, next].slice(-12);

  return current.map((item, index) => (index === existingIndex ? next : item));
}

/**
 * Renders or coordinates assistant Progress Key for the Assistant chat UI flow.
 */
function assistantProgressKey(event: AssistantChatProgressEvent): string {
  return [
    event.request_id,
    event.workflow,
    event.task,
    event.pass_number,
    event.attempt ?? 'none',
  ].join(':');
}

/**
 * Renders or coordinates Assistant Progress View for the Assistant chat UI flow.
 */
function AssistantProgressView({
  events,
  nowMs,
}: {
  events: AssistantProgressListItem[];
  nowMs: number;
}) {
  if (events.length === 0) {
    return (
      <div className="assistant-progress-panel">
        <small>Waiting for backend progress...</small>
      </div>
    );
  }

  const active = events[events.length - 1];
  const overallSeconds = active ? elapsedSeconds(active.overall_elapsed_seconds, active, nowMs) : 0;
  const taskSeconds = active ? elapsedSeconds(active.task_elapsed_seconds, active, nowMs) : 0;

  return (
    <div className="assistant-progress-panel">
      <div className="assistant-progress-current">
        <strong>{assistantProgressTaskTitle(active) ?? 'Assistant task'}</strong>
        <small>
          Task {formatElapsedSeconds(taskSeconds)} · Overall {formatElapsedSeconds(overallSeconds)}
        </small>
      </div>
      <div className="assistant-progress-events">
        {events.map((event) => (
          <div
            key={assistantProgressKey(event)}
            className={`assistant-progress-event ${event.status}`}
          >
            <span>{assistantProgressTaskTitle(event) ?? 'Assistant task'}</span>
            <small>
              Pass {event.pass_number} · {event.status} · Task{' '}
              {formatElapsedSeconds(elapsedSeconds(event.task_elapsed_seconds, event, nowMs))} ·
              Overall{' '}
              {formatElapsedSeconds(elapsedSeconds(event.overall_elapsed_seconds, event, nowMs))}
            </small>
            {event.detail && <small>{event.detail}</small>}
          </div>
        ))}
      </div>
    </div>
  );
}

/**
 * Renders or coordinates assistant Progress Task Title for the Assistant chat UI flow.
 */
function assistantProgressTaskTitle(event: AssistantProgressListItem | undefined): string | null {
  if (!event) return null;
  const label = assistantProgressLabelWithoutPass(event.label);
  if (label && !assistantProgressLabelIsGeneric(label, event)) return label;

  switch (event.task) {
    case 'prepare_context':
      return 'Prepare context';
    case 'model_pass':
      return event.workflow === 'assistant_decomposed_broad_rewrite'
        ? 'Run broad rewrite phase'
        : 'Generate assistant response';
    case 'rewrite':
      return 'Rewrite selected text';
    case 'expand':
      return 'Expand selected text';
    case 'condense':
      return 'Condense selected text';
    case 'semantic_contract':
      return 'Prepare semantic rewrite contract';
    case 'schema_repair':
      return 'Repair response schema';
    case 'repair_request':
      return 'Request rewrite repair';
    case 'context_request':
      return 'Load requested context';
    case 'complete':
      return 'Complete assistant response';
    case 'analyze':
      return 'Find affected sections';
    case 'plan':
      return 'Plan section rewrites';
    case 'blueprint':
      return 'Prepare section blueprint';
    case 'section':
      return 'Rewrite section';
    default:
      return event.task ? event.task.replace(/_/g, ' ') : null;
  }
}

/**
 * Renders or coordinates assistant Progress Label Without Pass for the Assistant chat UI flow.
 */
function assistantProgressLabelWithoutPass(label: string | null | undefined): string {
  return (label ?? '')
    .replace(/\s*\(pass\s+\d+\)\s*$/i, '')
    .replace(/\s+pass\s+\d+\s*$/i, '')
    .trim();
}

/**
 * Renders or coordinates assistant Progress Label Is Generic for the Assistant chat UI flow.
 */
function assistantProgressLabelIsGeneric(label: string, event: AssistantProgressListItem): boolean {
  if (event.task === 'prepare_context' && /^preparing assistant$/i.test(label)) return true;
  if (event.task === 'model_pass' && /^assistant model$/i.test(label)) return true;
  return false;
}

/**
 * Renders or coordinates elapsed Seconds for the Assistant chat UI flow.
 */
function elapsedSeconds(
  baselineSeconds: number,
  event: AssistantProgressListItem,
  nowMs: number,
): number {
  if (event.status !== 'running') return baselineSeconds;
  return baselineSeconds + Math.max(0, Math.floor((nowMs - event.receivedAtMs) / 1000));
}

/**
 * Renders or coordinates format Elapsed Seconds for the Assistant chat UI flow.
 */
function formatElapsedSeconds(seconds: number): string {
  const wholeSeconds = Math.max(0, Math.floor(seconds));
  const minutes = Math.floor(wholeSeconds / 60);
  const remainder = wholeSeconds % 60;
  if (minutes === 0) return `${remainder}s`;
  return `${minutes}m ${remainder.toString().padStart(2, '0')}s`;
}

/**
 * Renders or coordinates Assistant Retrieval Steps View for the Assistant chat UI flow.
 */
function AssistantRetrievalStepsView({ steps }: { steps: AssistantRetrievalStep[] }) {
  const [expanded, setExpanded] = useState(false);

  if (steps.length === 0) return null;

  return (
    <section className="assistant-retrieval" aria-label="Assistant document requests">
      <button
        type="button"
        className="assistant-retrieval-head"
        aria-expanded={expanded}
        onClick={() => setExpanded((current) => !current)}
      >
        <span>Document requests</span>
        <span>
          {expanded ? 'Hide' : 'Show'} · {steps.length} pass{steps.length === 1 ? '' : 'es'}
        </span>
      </button>
      {expanded && (
        <div className="assistant-retrieval-steps">
          {steps.map((step) => (
            <div key={`retrieval-pass-${step.pass_number}`} className="assistant-retrieval-step">
              <div className="assistant-retrieval-step-head">
                <span>Pass {step.pass_number}</span>
                <small>{step.continued ? 'Loaded and continued' : 'No further request'}</small>
              </div>
              <div className="assistant-retrieval-docs">
                {step.requested_documents.map((document) => (
                  <div
                    key={`${step.pass_number}-${document.story_id}-${document.document_id}`}
                    className="assistant-retrieval-doc"
                  >
                    <span>{document.title}</span>
                    <small>
                      {document.story_id}/{document.document_id} ·{' '}
                      {retrievalResolutionLabel(document.resolution)}
                    </small>
                    {document.reason && <small>{document.reason}</small>}
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

/**
 * Renders or coordinates retrieval Resolution Label for the Assistant chat UI flow.
 */
function retrievalResolutionLabel(resolution: string): string {
  switch (resolution) {
    case 'added':
      return 'loaded into context';
    case 'already_in_context':
      return 'already in context';
    case 'active_document':
      return 'active document';
    case 'not_found':
      return 'not found';
    default:
      return resolution.replace(/_/g, ' ');
  }
}

/**
 * Renders or coordinates Assistant Decomposed Rewrite View for the Assistant chat UI flow.
 */
function AssistantDecomposedRewriteView({
  trace,
}: {
  trace?: AssistantDecomposedRewriteTrace | null;
}) {
  const [expanded, setExpanded] = useState(false);

  if (!trace) return null;

  const completeCount = trace.section_traces.filter(
    (section) => section.status === 'success',
  ).length;
  const totalCount = trace.planned_sections.length || trace.section_traces.length;

  return (
    <section className="assistant-decomposed-rewrite" aria-label="Broad rewrite progress">
      <button
        type="button"
        className="assistant-retrieval-head"
        aria-expanded={expanded}
        onClick={() => setExpanded((current) => !current)}
      >
        <span>Broad rewrite</span>
        <span>
          {trace.status} · {completeCount}/{totalCount} sections
        </span>
      </button>
      {expanded && (
        <div className="assistant-rewrite-trace">
          <div className="assistant-rewrite-phases">
            {trace.phases.map((phase) => (
              <div
                key={`${phase.phase}-${phase.summary}`}
                className={`assistant-rewrite-phase ${phase.status}`}
              >
                <span>{phase.phase.replace(/_/g, ' ')}</span>
                <small>{phase.summary}</small>
              </div>
            ))}
          </div>
          {trace.section_traces.length > 0 && (
            <div className="assistant-rewrite-sections">
              {trace.section_traces.map((section) => (
                <div
                  key={section.section_id}
                  className={`assistant-rewrite-section ${section.status}`}
                >
                  <span>{section.title}</span>
                  <small>
                    {section.status} · {section.attempts} attempt{section.attempts === 1 ? '' : 's'}
                  </small>
                  {section.summary && <small>{section.summary}</small>}
                  {section.validation_errors.length > 0 && (
                    <small>{section.validation_errors.join('; ')}</small>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
