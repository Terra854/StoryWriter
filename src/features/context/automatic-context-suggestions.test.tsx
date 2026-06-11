/**
 * Tests Automatic context suggestions behavior for the context feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Automatic Context Suggestions.
 */
import { expect, it } from 'vitest';

import {
  automaticSuggestionCandidates,
  buildAutomaticContextSuggestions,
} from './automatic-context-suggestions.store';
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/**
 * Stores the entries value used by the Automatic context suggestions workflow.
 */
const entries: WorkspaceWorldEntry[] = [
  {
    id: 'entry_yuzuki',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Yuzuki Akiyama',
    aliases: ['Sunlit ballerina'],
    status: 'canon',
    summary: 'Dances in daylight.',
    notes_path: 'world/entries/entry_yuzuki.md',
    pinned: false,
  },
  {
    id: 'entry_aiko',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Aiko',
    aliases: [],
    status: 'draft',
    summary: 'Pinned reference.',
    notes_path: 'world/entries/entry_aiko.md',
    pinned: true,
  },
];

/**
 * Covers the behavior where the app suggests unpinned entries mentioned by name or alias.
 */
it('suggests unpinned entries mentioned by name or alias', () => {
  const suggestions = buildAutomaticContextSuggestions({
    entries,
    activeText: 'The sunlit ballerina steps into the theatre.',
  });

  expect(suggestions).toHaveLength(1);
  expect(suggestions[0].candidate.id).toBe('entry_yuzuki');
  expect(suggestions[0].matched_labels).toEqual(['Sunlit ballerina']);
  expect(automaticSuggestionCandidates(suggestions)[0].source).toBe('automatic');
});

/**
 * Covers the behavior where the app honors ignored entry ids.
 */
it('honors ignored entry ids', () => {
  const suggestions = buildAutomaticContextSuggestions({
    entries,
    activeText: 'Yuzuki Akiyama steps into the theatre.',
    ignoredEntryIds: ['entry_yuzuki'],
  });

  expect(suggestions).toEqual([]);
});
