/**
 * Owns client-side state transitions for Selection ai actions. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ManuscriptCursorPosition } from '../../shared/components/ManuscriptEditor';
import { sourceOffset } from '../editor/scene-boundaries';
import { dividesSourceUnit, validInsertion } from './inline-suggestion-review.cursor';
import { matchesOccurrence } from './inline-suggestion-review.progress';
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
  continue: 'Continue from cursor',
  rewrite: 'Rewrite selection',
  expand: 'Expand selection',
  condense: 'Condense selection',
};

/**
 * Stores the WORKFLOW INSTRUCTIONS value used by the Selection ai actions workflow.
 */
const WORKFLOW_INSTRUCTIONS: Record<SelectionAiWorkflow, string> = {
  continue:
    'Draft new prose at the cursor. Preserve the established voice, viewpoint and tense. Do not repeat surrounding prose or resolve open questions without direction.',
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

/** Resolve CodeMirror's LF offsets against the current raw source. Never substitute
 * fresh text for a stale selection, even when it happens to have the same length. */
export function sourceSelectionRange(selection: ManuscriptCursorPosition, content: string) {
  const start = sourceOffset(content, selection.selectionStart);
  const end = sourceOffset(content, selection.selectionEnd);
  const text = content.slice(start, end);
  return text.replace(/\r\n?/g, '\n') === selection.selectedText ? { start, end, text } : null;
}

/**
 * Performs the default Selection Instruction operation used by the Selection ai actions
 * workflow.
 */
export function defaultSelectionInstruction(workflow: SelectionAiWorkflow): string {
  return WORKFLOW_INSTRUCTIONS[workflow];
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
      return (
        nextContent.slice(0, hunk.rangeStart) +
        hunk.replacementText +
        nextContent.slice(hunk.rangeEnd)
      );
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
  if (suggestion.workflow === 'continue' && !validInsertion(content, suggestion)) return null;
  const hunks = suggestion.hunks?.length
    ? suggestion.hunks
    : [
        {
          id: suggestion.id,
          originalText: suggestion.originalText,
          replacementText: suggestion.replacementText,
          rangeStart: suggestion.rangeStart,
          rangeEnd: suggestion.rangeEnd,
          status: 'pending' as const,
        },
      ];
  if (hunks.length === 1) {
    const only = hunks[0];
    if (
      only.originalText !== suggestion.originalText ||
      only.replacementText !== suggestion.replacementText ||
      only.rangeStart !== suggestion.rangeStart ||
      only.rangeEnd !== suggestion.rangeEnd
    )
      return null;
  }
  return resolveMultiHunkSuggestionForContent(content, { ...suggestion, hunks });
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

  const seen = new Set<string>();
  for (const hunk of suggestion.hunks) {
    if (!hunk.id || seen.has(hunk.id) || hunk.status !== 'pending') return null;
    seen.add(hunk.id);
    const resolved = resolveHunkForContent(content, hunk, suggestion.workflow === 'continue');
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
    // Show exactly what will be inserted. Retain explicit CRLF/CR in the proposal and
    // adapt only bare generated LF breaks to the local manuscript convention.
    const replacementText = localLineBreaks(content, resolved);
    if (resolved.originalText === replacementText) return null;
    resolvedHunks.push({ ...resolved, replacementText });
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

/** Prefer line breaks in the selected passage, then its local paragraph. There is
 * no author convention to inherit in an empty document or an unbroken first line. */
function localLineBreaks(content: string, hunk: SelectionAiSuggestion['hunks'][number]) {
  const proposed = hunk.replacementText;
  if (!/(?<!\r)\n/.test(proposed)) return proposed;
  const breaks = /\r\n?|\n/;
  const near = content.slice(Math.max(0, hunk.rangeStart - 512), hunk.rangeStart);
  const separator =
    hunk.originalText.match(breaks)?.[0] ??
    near.match(/\r\n?|\n/g)?.slice(-1)[0] ??
    content.slice(hunk.rangeEnd, hunk.rangeEnd + 512).match(breaks)?.[0] ??
    content.match(breaks)?.[0];
  return separator && separator !== '\n' ? proposed.replace(/(?<!\r)\n/g, separator) : proposed;
}

/**
 * Performs the resolve Hunk For Content operation used by the Selection ai actions workflow.
 */
function resolveHunkForContent(
  content: string,
  hunk: SelectionAiSuggestion['hunks'][number],
  insertion: boolean,
): SelectionAiSuggestion['hunks'][number] | null {
  const { rangeStart: start, rangeEnd: end } = hunk;
  if (
    !Number.isSafeInteger(start) ||
    !Number.isSafeInteger(end) ||
    start < 0 ||
    end < start ||
    end - start !== hunk.originalText.length ||
    !hunk.replacementText.trim() ||
    hunk.originalText === hunk.replacementText
  )
    return null;
  if (dividesSourceUnit(content, start) || dividesSourceUnit(content, end) ||
      !matchesOccurrence(content, hunk)) return null;
  if (!hunk.originalText && !insertion && (content.length !== 0 || start !== 0)) return null;

  if (content.slice(start, end) === hunk.originalText) {
    return { ...hunk, rangeStart: start, rangeEnd: end };
  }

  if (!hunk.originalText) return null;

  const firstMatch = content.indexOf(hunk.originalText);
  if (firstMatch < 0) return null;
  const secondMatch = content.indexOf(hunk.originalText, firstMatch + 1);
  if (secondMatch >= 0) return null;
  if (
    dividesSourceUnit(content, firstMatch) ||
    dividesSourceUnit(content, firstMatch + hunk.originalText.length)
  )
    return null;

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
    replacementTextFromActions(response.parsed_response?.proposed_actions) || '';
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
