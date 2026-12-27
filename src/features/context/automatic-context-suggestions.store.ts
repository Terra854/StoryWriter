/** Derive display-only suggestions from the same verified occurrences shown by the editor. */
import { resolveEntityMentions } from './inline-entity-links.store';
import type { PinContextCandidate } from './pin-context-entries.types';
import type {
  AutomaticContextSuggestion,
  AutomaticContextSuggestionSource,
} from './automatic-context-suggestions.types';

/** Keep hidden and pinned entries in alias resolution. Neither is a disambiguation decision. */
export function buildAutomaticContextSuggestions({
  entries,
  activeText,
  selectionText = '',
  question = '',
  ignoredEntryIds = [],
  links = [],
}: AutomaticContextSuggestionSource): AutomaticContextSuggestion[] {
  const ignored = new Set(ignoredEntryIds);
  const byId = new Map(entries.map((entry) => [entry.id, entry]));
  const results = new Map<string, AutomaticContextSuggestion>();
  for (const [text, priority, reason] of [
    [selectionText, 5, 'Mentioned in current selection'],
    [question, 7, 'Mentioned in assistant question'],
    [activeText, 10, 'Mentioned in active document'],
  ] as const) {
    for (const mention of resolveEntityMentions(text, entries, priority === 10 ? links : [])) {
      const entry = mention.entryId ? byId.get(mention.entryId) : undefined;
      if (!entry || entry.pinned || ignored.has(entry.id)) continue;
      const suggestion: AutomaticContextSuggestion = results.get(entry.id) ?? {
        candidate: {
          item_type: 'world_entry',
          id: entry.id,
          title: entry.name,
          content: entry.summary,
          priority,
          reason,
          source: 'automatic',
          inclusion: 'selected',
        },
        mention_count: 0,
        matched_labels: [],
      };
      if (mention.explicit) {
        suggestion.candidate.reason = 'Linked by author in active document';
        suggestion.candidate.priority = 4;
      }
      if (!suggestion.matched_labels.includes(mention.label))
        suggestion.matched_labels.push(mention.label);
      suggestion.mention_count += 1;
      results.set(entry.id, suggestion);
    }
  }
  return [...results.values()].sort(
    (a, b) =>
      b.mention_count - a.mention_count ||
      a.candidate.priority - b.candidate.priority ||
      a.candidate.title.localeCompare(b.candidate.title) ||
      a.candidate.id.localeCompare(b.candidate.id),
  );
}

/** Supply only resolved candidates to context selection. */
export function automaticSuggestionCandidates(
  suggestions: AutomaticContextSuggestion[],
): PinContextCandidate[] {
  return suggestions.map((suggestion) => suggestion.candidate);
}
