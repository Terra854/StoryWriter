/** Keeps inline highlighting, suggestions and guarded author choices on the same occurrence. */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { buildAutomaticContextSuggestions } from './automatic-context-suggestions.store';
import { buildInlineEntityLinks, resolveEntityMentions } from './inline-entity-links.store';
import { EntityMentionChoices } from './entity-mention-choices';
import { bindEntityLink } from './inline-entity-links.api';
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

vi.mock('./inline-entity-links.api', () => ({ bindEntityLink: vi.fn() }));

/** Two entries sharing an alias make array order a deliberately invalid tie breaker. */
const entries: WorkspaceWorldEntry[] = ['Bela', 'Ari'].map((name) => ({
  id: name,
  project_id: 'p',
  category_id: 'people',
  name,
  aliases: ['Nara'],
  pinned: false,
  notes_path: '',
  status: 'draft',
  summary: '',
}));
const owner = { project_id: 'p', resolved_root: '/opened/p' };
const text = 'İ 🌊 é Nara.';
const document = {
  story_id: 's',
  document_id: 'd',
  title: 'Chapter',
  word_count: 4,
  scene_count: 1,
  content: text,
  disk_version: 'version',
  last_saved_at: null,
};
const chosen = {
  id: 'choice',
  document_id: 'd',
  entry_id: 'Bela',
  range_start: text.indexOf('Nara'),
  range_end: text.indexOf('Nara') + 4,
  text: 'Nara',
  status: 'verified',
};

/** Lowercase expansion and surrogate pairs must not move the editable span. */
it('uses original UTF-16 positions and never decides a tie by order, pin or dismissal', () => {
  for (const order of [entries, [...entries].reverse()]) {
    expect(buildInlineEntityLinks(text, order, 'd')).toEqual([]);
    expect(resolveEntityMentions(text, order)[0]).toMatchObject({
      start: 8,
      end: 12,
      candidates: ['Ari', 'Bela'],
    });
    expect(
      buildAutomaticContextSuggestions({
        entries: order,
        activeText: text,
        ignoredEntryIds: ['Ari'],
      }),
    ).toEqual([]);
    expect(buildInlineEntityLinks(text, order, 'd', [chosen])[0].entry_id).toBe('Bela');
    expect(
      buildAutomaticContextSuggestions({ entries: order, activeText: text, links: [chosen] })[0]
        .candidate.id,
    ).toBe('Bela');
    expect(
      buildAutomaticContextSuggestions({ entries: order, activeText: '', links: [chosen] }),
    ).toEqual([]);
    expect(
      buildInlineEntityLinks(text, [entries[1]], 'd', [{ ...chosen, status: 'missing' }]),
    ).toEqual([]);
  }
});

/** A stale write leaves the choice visible, with a safe recovery message. */
it('binds only a saved quote and preserves a dirty editor or conflict', async () => {
  const onSaved = vi.fn();
  const props = { owner, projectPath: '/p', document, text, entries, onSaved };
  const view = render(<EntityMentionChoices {...props} dirty />);
  const choose = () => screen.getByRole('button', { name: /Ari/ });
  expect(choose()).toBeDisabled();
  view.rerender(<EntityMentionChoices {...props} dirty={false} />);
  vi.mocked(bindEntityLink).mockRejectedValueOnce(new Error('save_conflict'));
  fireEvent.click(choose());
  expect(await screen.findByRole('alert')).toHaveTextContent(/reload/i);
  expect(bindEntityLink).toHaveBeenCalledWith(
    '/p',
    expect.objectContaining({
      owner,
      entryId: 'Ari',
      rangeStart: 8,
      rangeEnd: 12,
      text: 'Nara',
      expectedDiskVersion: 'version',
    }),
  );
  expect(onSaved).not.toHaveBeenCalled();
});

/** A changed version must not fall back to one of several identical paragraphs. */
it('distinguishes repeated names by neighborhood and reports lost anchors', () => {
  const repeated = 'Nara said no. Nara said yes.';
  const link = {
    ...chosen,
    range_start: 14,
    range_end: 18,
    anchor: {
      source: { kind: 'manuscript' as const, project_id: 'p', story_id: 's', document_id: 'd' },
      version: 'old',
      field: 'body',
      start: 14,
      end: 18,
      quote: 'Nara',
      before: 'Nara said no. ',
      after: ' said yes.',
      title: 'Chapter',
      story_name: null,
    },
  };
  expect(buildInlineEntityLinks('😀 ' + repeated, entries, 'd', [link])).toMatchObject([
    { entry_id: 'Bela', range_start: 17 },
  ]);
  expect(buildInlineEntityLinks(repeated + ' ' + repeated, entries, 'd', [link])).toEqual([]);
  const { rerender } = render(
    <EntityMentionChoices
      projectPath="/p"
      owner={owner}
      document={{ ...document, entity_links: [link] }}
      text={''}
      entries={entries}
      onSaved={vi.fn()}
    />,
  );
  expect(screen.getByText(/Text changed/)).toBeInTheDocument();
  rerender(
    <EntityMentionChoices
      projectPath="/p"
      owner={owner}
      document={{ ...document, entity_links: [link] }}
      text={text}
      entries={[]}
      onSaved={vi.fn()}
    />,
  );
  expect(screen.getByText(/Entry missing/)).toBeInTheDocument();
});

/** One guarded command returns only metadata to the shell, leaving the editor in charge of text. */
it('returns the chosen owner and resulting guarded version after a successful bind', async () => {
  const onSaved = vi.fn();
  const action = vi.mocked(bindEntityLink);
  action.mockResolvedValueOnce({
    links: [chosen],
    workspace: {
      project_id: 'p',
      root_path: '/p',
    },
    story_id: 's',
    document_id: 'd',
    disk_version: 'updated',
  });
  render(
    <EntityMentionChoices
      projectPath="/p"
      owner={owner}
      document={document}
      text={text}
      entries={entries}
      onSaved={onSaved}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Bela' }));
  await vi.waitFor(() =>
    expect(onSaved).toHaveBeenCalledWith(
      expect.objectContaining({ disk_version: 'updated', links: [chosen] }),
    ),
  );
});
