/**
 * Covers the Context assembly from worldbuilding workflow at the React integration layer.
 * These tests document the expected user flow and component collaboration.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ContextAssemblyFromWorldbuildingView } from '../../src/features/ai/context-assembly-from-worldbuilding';

/**
 * Covers the behavior where the app previews pinned and automatic worldbuilding context with selection reasons.
 */
it('previews pinned and automatic worldbuilding context with selection reasons', () => {
  render(
    <ContextAssemblyFromWorldbuildingView
      response={{
        active_document: {
          story_id: 'story-main',
          document_id: 'chapter-1',
          title: 'Chapter 1',
          excerpt: 'Lyra reached the Citadel.',
          word_count: 4,
          scene_count: 1,
        },
        context_plan: {
          id: 'context_plan_chapter-1_assistant_chat',
          workflow: 'assistant_chat',
          included: [
            {
              item_type: 'world_entry',
              id: 'entry_lyra',
              title: 'Lyra',
              content: 'Bell listener.',
              reason: 'Pinned by user',
              priority: 0,
            },
            {
              item_type: 'world_entry',
              id: 'entry_citadel',
              title: 'Citadel',
              content: 'Broken spires.',
              reason: 'Mentioned in active document or question',
              priority: 10,
            },
          ],
          excluded: [],
          truncated: [],
          estimated_input_tokens: 44,
          limit: 32768,
        },
        context_candidates: [],
        workspace: {
          project_id: 'project-1',
          project_name: 'Project',
          root_path: '/tmp/project',
          active_story_id: 'story-main',
          active_document_id: 'chapter-1',
          active_tab_id: null,
          open_tabs: [],
          tabs_initialized: false,
          stories: [],
          documents: [],
          world_entries: [],
        },
      }}
    />,
  );

  expect(screen.getByRole('region', { name: 'AI context used' })).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Context used/ }));
  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(screen.getByText('Pinned by user')).toBeInTheDocument();
  expect(screen.getByText('Citadel')).toBeInTheDocument();
  expect(screen.getByText('Mentioned in active document or question')).toBeInTheDocument();
});
