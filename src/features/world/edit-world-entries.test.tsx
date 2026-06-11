/**
 * Tests Edit world entries behavior for the world feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Edit World Entries.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { EditWorldEntriesView } from './edit-world-entries';

import {
  aliasesFromText,
  applyWorldEntryProposal,
  isWorldEntryDraftDirty,
  normalizeWorldEntryDraft,
  worldEntryDetailsToDraft,
  worldEntryDetailsToDocumentInput,
} from './edit-world-entries.store';

vi.mock('../../shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
    className,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
    className?: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the details value used by the Edit world entries workflow.
 */
const details = {
  entry: {
    id: 'entry_lyra',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Lyra',
    aliases: ['Listener'],
    status: 'draft',
    summary: 'Bell listener.',
    notes_path: 'world/entries/entry_lyra.md',
    pinned: false,
  },
  notes: '# Lyra\n',
  facts: [],
  workspace: {
    project_id: 'project-1',
    project_name: 'World Project',
    root_path: '/tmp/world-project',
    active_story_id: null,
    active_document_id: null,
    active_tab_id: null,
    open_tabs: [],
    tabs_initialized: false,
    stories: [],
    documents: [],
    world_categories: [],
    world_entries: [],
  },
};

/**
 * Covers the behavior where the app builds a direct-edit draft from entry details.
 */
it('builds a direct-edit draft from entry details', () => {
  expect(worldEntryDetailsToDraft(details)).toEqual({
    categoryId: 'cat_character',
    name: 'Lyra',
    aliases: ['Listener'],
    status: 'draft',
    summary: 'Bell listener.',
    notes: '# Lyra',
    facts: [],
  });
});

/**
 * Covers the behavior where the app maps world entry details to a document-style tab input.
 */
it('maps world entry details to a document-style tab input', () => {
  expect(worldEntryDetailsToDocumentInput(details)).toEqual(
    expect.objectContaining({
      kind: 'worldEntry',
      entryId: 'entry_lyra',
      storyId: null,
      documentId: null,
      title: 'Lyra',
      content: '# Lyra\n',
      wordCount: 1,
      sceneCount: 1,
    }),
  );
});

/**
 * Covers the behavior where the app renders world entries as title plus prose instead of a metadata form.
 */
it('renders world entries as title plus prose instead of a metadata form', () => {
  const onTitleChange = vi.fn();
  const onContentChange = vi.fn();

  render(
    <EditWorldEntriesView
      entryId="entry_lyra"
      title="Lyra"
      content="# Lyra"
      dirty
      wordCount={1}
      onTitleChange={onTitleChange}
      onContentChange={onContentChange}
    />,
  );

  fireEvent.change(screen.getByLabelText('Document title'), { target: { value: 'Lyra Venn' } });
  fireEvent.change(screen.getByLabelText('Manuscript editor'), {
    target: { value: '# Lyra Venn' },
  });

  expect(onTitleChange).toHaveBeenCalledWith('Lyra Venn');
  expect(onContentChange).toHaveBeenCalledWith('# Lyra Venn');
  expect(screen.queryByLabelText('Category')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Status')).not.toBeInTheDocument();
  expect(screen.queryByText('Save entry')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app tracks dirty state after direct world entry edits.
 */
it('tracks dirty state after direct world entry edits', () => {
  const initial = worldEntryDetailsToDraft(details);
  expect(isWorldEntryDraftDirty(initial, initial)).toBe(false);
  expect(isWorldEntryDraftDirty(initial, { ...initial, name: 'Lyra Venn' })).toBe(true);
});

/**
 * Covers the behavior where the app normalizes aliases and applies staged AI proposals without auto-saving.
 */
it('normalizes aliases and applies staged AI proposals without auto-saving', () => {
  const draft = worldEntryDetailsToDraft(details);
  const next = applyWorldEntryProposal(draft, {
    id: 'proposal_1',
    entry_id: 'entry_lyra',
    instruction: 'Add gate acoustics.',
    summary: null,
    notes: '# Lyra\n\n## Proposed edit\nAdd gate acoustics.',
    facts: [],
    status: 'proposed',
  });

  expect(next.notes).toContain('gate acoustics');
  expect(aliasesFromText('Lyra, Listener, Lyra')).toEqual(['Lyra', 'Listener']);
  expect(
    normalizeWorldEntryDraft({ ...draft, aliases: aliasesFromText('Lyra, Lyra') }).aliases,
  ).toEqual(['Lyra']);
});
