/**
 * Owns client-side state transitions for Automatic context suggestions. Views use this store
 * so loading, selection, and dirty-state decisions remain centralized.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import type { PinContextCandidate } from './pin-context-entries.types';
import type {
  AutomaticContextSuggestion,
  AutomaticContextSuggestionSource,
} from './automatic-context-suggestions.types';

/**
 * Performs the build Automatic Context Suggestions operation used by the Automatic context
 * suggestions workflow.
 */
export function buildAutomaticContextSuggestions({
  entries,
  activeText,
  selectionText = '',
  question = '',
  ignoredEntryIds = [],
}: AutomaticContextSuggestionSource): AutomaticContextSuggestion[] {
  const pinnedIds = new Set(entries.filter((entry) => entry.pinned).map((entry) => entry.id));
  const ignoredIds = new Set(ignoredEntryIds);
  const haystacks = {
    activeText: activeText.toLocaleLowerCase(),
    selectionText: selectionText.toLocaleLowerCase(),
    question: question.toLocaleLowerCase(),
  };

  return entries
    .filter((entry) => !pinnedIds.has(entry.id))
    .filter((entry) => !ignoredIds.has(entry.id))
    .map((entry) => automaticSuggestionForEntry(entry, haystacks))
    .filter((suggestion): suggestion is AutomaticContextSuggestion => suggestion !== null)
    .sort(
      (left, right) =>
        right.mention_count - left.mention_count ||
        left.candidate.priority - right.candidate.priority ||
        left.candidate.title.localeCompare(right.candidate.title),
    );
}

/**
 * Performs the automatic Suggestion Candidates operation used by the Automatic context
 * suggestions workflow.
 */
export function automaticSuggestionCandidates(
  suggestions: AutomaticContextSuggestion[],
): PinContextCandidate[] {
  return suggestions.map((suggestion) => suggestion.candidate);
}

/**
 * Performs the automatic Suggestion For Entry operation used by the Automatic context
 * suggestions workflow.
 */
function automaticSuggestionForEntry(
  entry: WorkspaceWorldEntry,
  haystacks: { activeText: string; selectionText: string; question: string },
): AutomaticContextSuggestion | null {
  const labels = [entry.name, ...(entry.aliases ?? [])]
    .map((label) => label.trim())
    .filter(Boolean);
  const matchedLabels: string[] = [];
  let mentionCount = 0;
  let priority = 30;

  labels.forEach((label) => {
    const normalized = label.toLocaleLowerCase();
    if (normalized.length < 2) return;

    const selectionCount = countLabelMentions(haystacks.selectionText, normalized);
    const questionCount = countLabelMentions(haystacks.question, normalized);
    const activeCount = countLabelMentions(haystacks.activeText, normalized);
    const total = selectionCount + questionCount + activeCount;
    if (total === 0) return;

    matchedLabels.push(label);
    mentionCount += total;
    if (selectionCount > 0) priority = Math.min(priority, 5);
    else if (questionCount > 0) priority = Math.min(priority, 7);
    else priority = Math.min(priority, 10);
  });

  if (mentionCount === 0) return null;

  return {
    candidate: {
      item_type: 'world_entry',
      id: entry.id,
      title: entry.name,
      content: entry.summary,
      reason:
        priority <= 5
          ? 'Mentioned in current selection'
          : priority <= 7
            ? 'Mentioned in assistant question'
            : 'Mentioned in active document',
      priority,
      source: 'automatic',
      inclusion: 'selected',
    },
    matched_labels: matchedLabels,
    mention_count: mentionCount,
  };
}

/**
 * Performs the count Label Mentions operation used by the Automatic context suggestions
 * workflow.
 */
function countLabelMentions(haystack: string, label: string): number {
  if (!haystack || !label) return 0;
  let count = 0;
  let index = haystack.indexOf(label);
  while (index >= 0) {
    const end = index + label.length;
    if (isBoundary(haystack, index - 1) && isBoundary(haystack, end)) {
      count += 1;
    }
    index = haystack.indexOf(label, end);
  }
  return count;
}

/**
 * Performs the is Boundary operation used by the Automatic context suggestions workflow.
 */
function isBoundary(value: string, index: number): boolean {
  if (index < 0 || index >= value.length) return true;
  const char = value[index];
  return !/[A-Za-z0-9_]/.test(char);
}
