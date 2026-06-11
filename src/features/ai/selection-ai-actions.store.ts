/**
 * Owns client-side state transitions for Selection ai actions. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ManuscriptCursorPosition } from '../../shared/components/ManuscriptEditor';
import type {
  SelectionAiActionResponse,
  SelectionAiSuggestion,
  SelectionAiWorkflow,
  SelectionTextRange,
} from './selection-ai-actions.types';

/**
 * Stores the WORKFLOW LABELS value used by the Selection ai actions workflow.
 */
const WORKFLOW_LABELS: Record<SelectionAiWorkflow, string> = {
  rewrite: 'Rewrite selection',
  expand: 'Expand selection',
  condense: 'Condense selection',
};

/**
 * Stores the WORKFLOW INSTRUCTIONS value used by the Selection ai actions workflow.
 */
const WORKFLOW_INSTRUCTIONS: Record<SelectionAiWorkflow, string> = {
  rewrite:
    'Rewrite the selected passage while preserving narrative intent, point of view, tense, and canon facts.',
  expand:
    'Expand the selected passage. Return replacement text that is longer than the selected text, using useful texture while preserving voice, continuity, and scene purpose.',
  condense:
    'Condense the selected passage. Return replacement text that is shorter than the selected text. Do not add new sensory detail, new story beats, or explanation; remove redundancy and tighten phrasing while preserving voice, chronology, and canon facts.',
};

/**
 * Performs the selection Has Text operation used by the Selection ai actions workflow.
 */
export function selectionHasText(selection: ManuscriptCursorPosition | null | undefined): boolean {
  return (
    !!selection &&
    selection.selectionEnd > selection.selectionStart &&
    selection.selectedText.trim().length > 0
  );
}

/**
 * Performs the range From Selection operation used by the Selection ai actions workflow.
 */
export function rangeFromSelection(selection: ManuscriptCursorPosition): SelectionTextRange {
  return {
    start: selection.selectionStart,
    end: selection.selectionEnd,
    text: selection.selectedText,
  };
}

/**
 * Performs the default Selection Instruction operation used by the Selection ai actions
 * workflow.
 */
export function defaultSelectionInstruction(workflow: SelectionAiWorkflow): string {
  return WORKFLOW_INSTRUCTIONS[workflow];
}

/**
 * Performs the build Ask Assistant Question From Selection operation used by the Selection ai
 * actions workflow.
 */
export function buildAskAssistantQuestionFromSelection(
  documentTitle: string,
  selectedText: string,
  userQuestion?: string,
): string {
  const lines = [
    `Answer about this selected passage from "${documentTitle}".`,
    'Use the active document and available context. Do not rewrite unless I ask for a rewrite.',
    '',
    selectedText.trim(),
  ];

  const trimmedQuestion = userQuestion?.trim();
  if (trimmedQuestion) {
    lines.push('', 'User question:', trimmedQuestion);
  }

  return lines.join('\n');
}

/**
 * Performs the apply Inline Suggestion operation used by the Selection ai actions workflow.
 */
export function applyInlineSuggestion(content: string, suggestion: SelectionAiSuggestion): string {
  const resolvedSuggestion = resolveInlineSuggestionForContent(content, suggestion);
  if (!resolvedSuggestion) return content;
  const hunks = resolvedSuggestion.hunks?.length
    ? resolvedSuggestion.hunks
    : [
        {
          id: `${resolvedSuggestion.id}_hunk_1`,
          rangeStart: resolvedSuggestion.rangeStart,
          rangeEnd: resolvedSuggestion.rangeEnd,
          originalText: resolvedSuggestion.originalText,
          replacementText: resolvedSuggestion.replacementText,
          status: 'pending' as const,
        },
      ];

  return [...hunks]
    .sort((left, right) => right.rangeStart - left.rangeStart)
    .reduce((nextContent, hunk) => {
      const start = clampRangeEdge(hunk.rangeStart, nextContent.length);
      const end = clampRangeEdge(hunk.rangeEnd, nextContent.length);
      return `${nextContent.slice(0, start)}${hunk.replacementText}${nextContent.slice(end)}`;
    }, content);
}

/**
 * Performs the resolve Inline Suggestion For Content operation used by the Selection ai
 * actions workflow.
 */
export function resolveInlineSuggestionForContent(
  content: string,
  suggestion: SelectionAiSuggestion,
): SelectionAiSuggestion | null {
  if (suggestion.hunks?.length > 1) {
    return resolveMultiHunkSuggestionForContent(content, suggestion);
  }

  const start = clampRangeEdge(suggestion.rangeStart, content.length);
  const end = clampRangeEdge(suggestion.rangeEnd, content.length);
  if (end < start) return null;

  if (content.slice(start, end) === suggestion.originalText) {
    return suggestionWithRange(suggestion, start, end);
  }

  if (!suggestion.originalText) return null;

  const firstMatch = content.indexOf(suggestion.originalText);
  if (firstMatch < 0) return null;
  const secondMatch = content.indexOf(suggestion.originalText, firstMatch + 1);
  if (secondMatch >= 0) return null;

  return suggestionWithRange(suggestion, firstMatch, firstMatch + suggestion.originalText.length);
}

/**
 * Performs the resolve Multi Hunk Suggestion For Content operation used by the Selection ai
 * actions workflow.
 */
function resolveMultiHunkSuggestionForContent(
  content: string,
  suggestion: SelectionAiSuggestion,
): SelectionAiSuggestion | null {
  const resolvedHunks: SelectionAiSuggestion['hunks'] = [];

  for (const hunk of suggestion.hunks) {
    const resolved = resolveHunkForContent(content, hunk);
    if (!resolved) return null;
    if (
      resolvedHunks.some((existing) =>
        rangesOverlap(
          existing.rangeStart,
          existing.rangeEnd,
          resolved.rangeStart,
          resolved.rangeEnd,
        ),
      )
    ) {
      return null;
    }
    resolvedHunks.push(resolved);
  }

  resolvedHunks.sort((left, right) => left.rangeStart - right.rangeStart);
  const first = resolvedHunks[0];
  const last = resolvedHunks[resolvedHunks.length - 1];
  if (!first || !last) return null;

  return {
    ...suggestion,
    rangeStart: first.rangeStart,
    rangeEnd: last.rangeEnd,
    originalText: resolvedHunks.map((hunk) => hunk.originalText).join('\n\n'),
    replacementText: resolvedHunks.map((hunk) => hunk.replacementText).join('\n\n'),
    hunks: resolvedHunks,
  };
}

/**
 * Performs the resolve Hunk For Content operation used by the Selection ai actions workflow.
 */
function resolveHunkForContent(
  content: string,
  hunk: SelectionAiSuggestion['hunks'][number],
): SelectionAiSuggestion['hunks'][number] | null {
  const start = clampRangeEdge(hunk.rangeStart, content.length);
  const end = clampRangeEdge(hunk.rangeEnd, content.length);
  if (end < start) return null;

  if (content.slice(start, end) === hunk.originalText) {
    return { ...hunk, rangeStart: start, rangeEnd: end };
  }

  if (!hunk.originalText) return null;

  const firstMatch = content.indexOf(hunk.originalText);
  if (firstMatch < 0) return null;
  const secondMatch = content.indexOf(hunk.originalText, firstMatch + 1);
  if (secondMatch >= 0) return null;

  return {
    ...hunk,
    rangeStart: firstMatch,
    rangeEnd: firstMatch + hunk.originalText.length,
  };
}

/**
 * Performs the ranges Overlap operation used by the Selection ai actions workflow.
 */
function rangesOverlap(
  leftStart: number,
  leftEnd: number,
  rightStart: number,
  rightEnd: number,
): boolean {
  return leftStart < rightEnd && rightStart < leftEnd;
}

/**
 * Performs the suggestion From Response operation used by the Selection ai actions workflow.
 */
export function suggestionFromResponse(
  response: SelectionAiActionResponse,
  fallbackSelection: SelectionTextRange,
  workflow: SelectionAiWorkflow,
): SelectionAiSuggestion {
  const suggestion = response.suggestion;
  if (suggestion?.replacementText) {
    return normalizeSuggestion(suggestion, fallbackSelection, workflow);
  }

  const replacementText =
    replacementTextFromActions(response.parsed_response?.proposed_actions) ||
    response.parsed_response?.user_visible_text ||
    fallbackSelection.text;
  const explanation = response.parsed_response?.user_visible_text || WORKFLOW_LABELS[workflow];

  return normalizeSuggestion(
    {
      id: `selection_${workflow}_${Date.now()}`,
      workflow,
      title: WORKFLOW_LABELS[workflow],
      explanation,
      rangeStart: fallbackSelection.start,
      rangeEnd: fallbackSelection.end,
      originalText: fallbackSelection.text,
      replacementText,
      hunks: [],
    },
    fallbackSelection,
    workflow,
  );
}

/**
 * Performs the replacement Text From Actions operation used by the Selection ai actions
 * workflow.
 */
function replacementTextFromActions(actions: unknown[] | undefined): string | null {
  if (!Array.isArray(actions)) return null;

  for (const action of actions) {
    if (!action || typeof action !== 'object') continue;
    const record = action as Record<string, unknown>;
    const actionType = String(record.action_type ?? record.type ?? '').trim();
    if (actionType !== 'stage_manuscript_text') continue;

    for (const field of [
      'replacement_text',
      'replacementText',
      'text',
      'content',
      'manuscript_text',
    ]) {
      const value = record[field];
      if (typeof value === 'string' && value.length > 0) return value;
    }
  }

  return null;
}

/**
 * Performs the normalize Suggestion operation used by the Selection ai actions workflow.
 */
function normalizeSuggestion(
  suggestion: SelectionAiSuggestion,
  fallbackSelection: SelectionTextRange,
  workflow: SelectionAiWorkflow,
): SelectionAiSuggestion {
  const rangeStart = Number.isFinite(suggestion.rangeStart)
    ? suggestion.rangeStart
    : fallbackSelection.start;
  const rangeEnd = Number.isFinite(suggestion.rangeEnd)
    ? suggestion.rangeEnd
    : fallbackSelection.end;
  const originalText = suggestion.originalText ?? fallbackSelection.text;
  const replacementText = suggestion.replacementText ?? fallbackSelection.text;
  const id = suggestion.id || `selection_${workflow}_${Date.now()}`;

  return {
    ...suggestion,
    id,
    workflow,
    title: suggestion.title || WORKFLOW_LABELS[workflow],
    explanation: suggestion.explanation || WORKFLOW_LABELS[workflow],
    rangeStart,
    rangeEnd,
    originalText,
    replacementText,
    hunks: suggestion.hunks?.length
      ? suggestion.hunks
      : [
          {
            id: `${id}_hunk_1`,
            rangeStart,
            rangeEnd,
            originalText,
            replacementText,
            status: 'pending',
          },
        ],
  };
}

/**
 * Performs the clamp Range Edge operation used by the Selection ai actions workflow.
 */
function clampRangeEdge(edge: number, length: number): number {
  if (!Number.isFinite(edge)) return 0;
  return Math.min(Math.max(0, edge), length);
}

/**
 * Performs the suggestion With Range operation used by the Selection ai actions workflow.
 */
function suggestionWithRange(
  suggestion: SelectionAiSuggestion,
  rangeStart: number,
  rangeEnd: number,
): SelectionAiSuggestion {
  return {
    ...suggestion,
    rangeStart,
    rangeEnd,
    hunks: suggestion.hunks.map((hunk) => ({
      ...hunk,
      rangeStart,
      rangeEnd,
    })),
  };
}
