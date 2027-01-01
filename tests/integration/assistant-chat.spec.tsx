/**
 * Covers the Assistant chat workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Assistant chat workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Assistant Project',
  root_path: '/tmp/assistant-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Assistant Project',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
  ],
  documents: [
    {
      id: 'chapter-1',
      story_id: 'story-main',
      title: 'Chapter 1',
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 5,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [
    {
      id: 'cat_character',
      project_id: 'project-1',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d8a76f',
      display_order: 1,
      default_open: true,
    },
  ],
  world_entries: [
    {
      id: 'entry_lyra',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Lyra',
      aliases: [],
      status: 'draft',
      summary: 'Bell listener.',
      notes_path: 'world/entries/entry_lyra.md',
      pinned: true,
    },
  ],
};

/**
 * Stores the active Document value used by the Assistant chat workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Lyra waits at the gate.',
  word_count: 5,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the model Profiles value used by the Assistant chat workflow.
 */
const modelProfiles = [
  {
    id: 'profile-local',
    name: 'Local Model',
    model_service_address: 'http://localhost:8001',
    model_name: 'local-model',
    request_mode: 'chat',
    context_limit: 32768,
    api_key: null,
    temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
    structured_output_reliability: 'medium',
    long_form_suitability: 'good',
    capability_notes: [],
    compatibility_status: 'passed',
    created_at: '2026-05-17T00:00:00Z',
    updated_at: '2026-05-17T00:00:00Z',
    last_tested_at: '2026-05-17T00:00:00Z',
  },
];

/** The real workspace hides and remounts the composer as panels and chapter owners change. */
it('parks private unsent questions through panel toggles and same-title chapter switches', () => {
  const onAskAssistant = vi.fn();
  const owner = {
    ...workspace,
    documents: [
      ...workspace.documents,
      { ...workspace.documents[0], id: 'chapter-2', display_order: 1 },
    ],
  };
  const chapter = (id: string) => (
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={owner}
      activeDocument={{ ...activeDocument, document_id: id }}
      documentTitle="Opening"
      documentContent="The gate opened."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />
  );
  const { rerender } = renderApp(chapter('chapter-1'));
  const toggle = () => fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  toggle();
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: 'Private idea' } });
  toggle();
  expect(screen.queryByLabelText('Ask assistant')).toBeNull();
  toggle();
  expect(screen.getByLabelText('Ask assistant')).toHaveValue('Private idea');
  rerender(chapter('chapter-2'));
  expect(screen.getByLabelText('Ask assistant')).toHaveValue('');
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: 'Other idea' } });
  rerender(chapter('chapter-1'));
  expect(screen.getByLabelText('Ask assistant')).toHaveValue('Private idea');
  expect(onAskAssistant).not.toHaveBeenCalled();
});

/**
 * Covers the behavior where the app opens assistant chat in the right panel and sends active document context.
 */
it('opens assistant chat in the right panel and sends active document context', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue({
    assistant_message: {
      id: 'assistant_chapter-1',
      role: 'assistant',
      text: 'Use Lyra as the anchor.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: {
      context_candidates: [
        {
          id: 'entry_lyra',
          title: 'Lyra',
          source: 'pinned',
          inclusion: 'guaranteed',
        },
      ],
    },
  });

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));

  const rightPanel = container.querySelector('.context');
  expect(rightPanel).not.toBeNull();
  expect(within(rightPanel as HTMLElement).getByText('Assistant')).toBeInTheDocument();
  expect(
    screen.queryByText('Configure a model profile before running AI workflows.'),
  ).not.toBeInTheDocument();

  fireEvent.change(within(rightPanel as HTMLElement).getByLabelText('Ask assistant'), {
    target: { value: 'What should I revise?' },
  });
  fireEvent.click(within(rightPanel as HTMLElement).getByRole('button', { name: 'Ask' }));

  expect(onAskAssistant).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: 'story-main',
      documentId: 'chapter-1',
      question: 'What should I revise?',
      conversationTurns: [],
      loadedDocument: {
        storyId: 'story-main',
        documentId: 'chapter-1',
        title: 'Chapter 1',
        content: 'Lyra waits at the gate.',
        wordCount: 5,
        sceneCount: 1,
      },
    }),
  );
  expect(await screen.findByText('Use Lyra as the anchor.')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app keeps assistant history per document and sends recent turns with follow-up asks.
 */
it('keeps assistant history per document and sends recent turns with follow-up asks', async () => {
  const firstResponse = {
    // Only a completed response is eligible for a future history preview.
    parsed_response: { status: 'success' },
    assistant_message: {
      id: 'assistant_chapter-1_first',
      role: 'assistant',
      text: 'Yuzuki is Yuzuki Akiyama.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: { context_candidates: [] },
  };
  const secondResponse = {
    assistant_message: {
      id: 'assistant_chapter-1_second',
      role: 'assistant',
      text: 'She is tied to the ballet thread.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: {
      context_plan: {
        id: 'context_plan_chapter-1_assistant_chat',
        workflow: 'assistant_chat',
        included: [
          {
            item_type: 'world_entry',
            id: 'entry_yuzuki',
            title: 'Yuzuki Akiyama',
            content: 'Cat character.',
            reason: 'Requested by model',
            priority: 0,
          },
        ],
        excluded: [],
        truncated: [],
        estimated_input_tokens: 320,
        limit: 32768,
      },
      context_candidates: [],
    },
  };
  const onAskAssistant = vi
    .fn()
    .mockResolvedValueOnce(firstResponse)
    .mockResolvedValueOnce(secondResponse);
  const chapterTwo = {
    ...activeDocument,
    document_id: 'chapter-2',
    title: 'Chapter 2',
    content: 'Aiko waits elsewhere.',
  };
  const workspaceWithTwoDocuments = {
    ...workspace,
    documents: [
      ...workspace.documents,
      {
        ...workspace.documents[0],
        id: 'chapter-2',
        title: 'Chapter 2',
        display_order: 1,
      },
    ],
  };

  const { container, rerender } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  let rightPanel = container.querySelector('.context') as HTMLElement;
  const askBox = within(rightPanel).getByLabelText('Ask assistant');

  fireEvent.change(askBox, { target: { value: 'Who is Yuzuki?' } });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));
  expect(await screen.findByText('Yuzuki is Yuzuki Akiyama.')).toBeInTheDocument();

  fireEvent.change(askBox, { target: { value: 'Are there details of her?' } });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));
  await waitFor(() => expect(onAskAssistant).toHaveBeenCalledTimes(2));
  expect(onAskAssistant).toHaveBeenLastCalledWith(
    expect.objectContaining({
      storyId: 'story-main',
      documentId: 'chapter-1',
      question: 'Are there details of her?',
      conversationTurns: [
        { role: 'user', text: 'Who is Yuzuki?' },
        { role: 'assistant', text: 'Yuzuki is Yuzuki Akiyama.' },
      ],
    }),
  );
  expect(await screen.findByText('She is tied to the ballet thread.')).toBeInTheDocument();

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={chapterTwo}
      documentTitle="Chapter 2"
      documentContent="Aiko waits elsewhere."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  rightPanel = container.querySelector('.context') as HTMLElement;
  await waitFor(() =>
    expect(within(rightPanel).queryByText('Yuzuki is Yuzuki Akiyama.')).not.toBeInTheDocument(),
  );
  expect(within(rightPanel).getByText('No messages yet.')).toBeInTheDocument();

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  rightPanel = container.querySelector('.context') as HTMLElement;
  expect(await within(rightPanel).findByText('Yuzuki is Yuzuki Akiyama.')).toBeInTheDocument();
  expect(within(rightPanel).getByText('Context used')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app keeps an in-flight assistant request attached to its original document while
 * switching tabs.
 */
it('keeps an in-flight assistant request attached to its original document while switching tabs', async () => {
  let resolveAsk: (response: {
    assistant_message: {
      id: string;
      role: 'assistant';
      text: string;
      created_at: string;
    };
    prepared_request: { context_candidates: never[] };
  }) => void = () => {};
  const onAskAssistant = vi.fn().mockReturnValue(
    new Promise((resolve) => {
      resolveAsk = resolve;
    }),
  );
  const chapterTwo = {
    ...activeDocument,
    document_id: 'chapter-2',
    title: 'Chapter 2',
    content: 'Aiko waits elsewhere.',
  };
  const workspaceWithTwoDocuments = {
    ...workspace,
    documents: [
      ...workspace.documents,
      {
        ...workspace.documents[0],
        id: 'chapter-2',
        title: 'Chapter 2',
        display_order: 1,
      },
    ],
  };

  const { container, rerender } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  let rightPanel = container.querySelector('.context') as HTMLElement;
  fireEvent.change(within(rightPanel).getByLabelText('Ask assistant'), {
    target: { value: 'Keep this running.' },
  });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));

  expect(onAskAssistant).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: 'story-main',
      documentId: 'chapter-1',
      question: 'Keep this running.',
    }),
  );
  expect(within(rightPanel).getByText('Keep this running.')).toBeInTheDocument();
  expect(within(rightPanel).getByRole('status')).toHaveTextContent(
    'Thinking through the current context...',
  );

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={chapterTwo}
      documentTitle="Chapter 2"
      documentContent="Aiko waits elsewhere."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  rightPanel = container.querySelector('.context') as HTMLElement;
  expect(within(rightPanel).getByText('No messages yet.')).toBeInTheDocument();
  expect(within(rightPanel).queryByRole('status')).not.toBeInTheDocument();

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  rightPanel = container.querySelector('.context') as HTMLElement;
  expect(within(rightPanel).getByRole('status')).toHaveTextContent(
    'Thinking through the current context...',
  );

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={chapterTwo}
      documentTitle="Chapter 2"
      documentContent="Aiko waits elsewhere."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  await act(async () => {
    resolveAsk({
      assistant_message: {
        id: 'assistant_chapter-1_delayed',
        role: 'assistant',
        text: 'Still attached to chapter one.',
        created_at: '2026-05-17T00:00:00Z',
      },
      prepared_request: { context_candidates: [] },
    });
  });

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithTwoDocuments}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );
  rightPanel = container.querySelector('.context') as HTMLElement;
  expect(await within(rightPanel).findByText('Still attached to chapter one.')).toBeInTheDocument();
  expect(within(rightPanel).queryByRole('status')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app shows the context selection used for an assistant response.
 */
it('shows the context selection used for an assistant response', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue({
    assistant_message: {
      id: 'assistant_chapter-1',
      role: 'assistant',
      text: 'Use Lyra as the anchor.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: {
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
        ],
        excluded: [
          {
            item_type: 'world_entry',
            id: 'entry_citadel',
            title: 'Citadel',
            content: 'Broken spires.',
            reason: 'Mentioned in active document or question; excluded by context budget',
            priority: 10,
          },
        ],
        truncated: [],
        estimated_input_tokens: 80,
        limit: 32768,
      },
      context_candidates: [],
    },
  });

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = container.querySelector('.context');
  fireEvent.change(within(rightPanel as HTMLElement).getByLabelText('Ask assistant'), {
    target: { value: 'What context is included?' },
  });
  fireEvent.click(within(rightPanel as HTMLElement).getByRole('button', { name: 'Ask' }));

  const contextUsed = await screen.findByRole('region', { name: 'AI context used' });
  expect(within(contextUsed).getByText('Context used')).toBeInTheDocument();
  expect(within(contextUsed).queryByText('Lyra')).not.toBeInTheDocument();
  fireEvent.click(within(contextUsed).getByRole('button', { name: /Context used/ }));
  expect(within(contextUsed).getByText('Lyra')).toBeInTheDocument();
  expect(within(contextUsed).getByText('Pinned by user')).toBeInTheDocument();
  expect(within(contextUsed).getByText('Citadel')).toBeInTheDocument();
  expect(
    within(contextUsed).getByText(
      'Mentioned in active document or question; excluded by context budget',
    ),
  ).toBeInTheDocument();
});

/**
 * Covers the behavior where the app sends pinned manuscript documents with assistant asks.
 */
it('sends pinned manuscript documents with assistant asks', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue({
    assistant_message: {
      id: 'assistant_chapter-1',
      role: 'assistant',
      text: 'Use the pinned reference.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: { context_candidates: [] },
  });
  const workspaceWithPinnedDocument = {
    ...workspace,
    documents: [
      ...workspace.documents,
      {
        id: 'chapter-2',
        story_id: 'story-main',
        title: 'Chapter 2',
        kind: 'chapter',
        status: 'draft',
        content_path: '',
        metadata_path: '',
        display_order: 1,
        word_count: 4,
        scene_count: 1,
        pinned: true,
        created_at: '',
        updated_at: '',
        last_saved_at: null,
      },
    ],
  };

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspaceWithPinnedDocument}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra waits at the gate."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = container.querySelector('.context');
  fireEvent.change(within(rightPanel as HTMLElement).getByLabelText('Ask assistant'), {
    target: { value: 'What should I revise?' },
  });
  fireEvent.click(within(rightPanel as HTMLElement).getByRole('button', { name: 'Ask' }));

  expect(onAskAssistant).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: 'story-main',
      documentId: 'chapter-1',
      contextDocuments: [
        {
          storyId: 'story-main',
          documentId: 'chapter-2',
          source: 'pinned',
          reason: 'Pinned document',
          priority: 0,
        },
      ],
    }),
  );
  expect(await screen.findByText('Use the pinned reference.')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app asks from an active world entry document.
 */
it('asks from an active world entry document', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue({
    assistant_message: {
      id: 'assistant_entry_lyra',
      role: 'assistant',
      text: 'Lean into the bell-listener detail.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: {
      context_candidates: [
        {
          id: 'entry_lyra',
          title: 'Lyra',
          source: 'pinned',
          inclusion: 'guaranteed',
        },
      ],
    },
  });
  const worldEntryDocument = {
    story_id: 'world-entry',
    document_id: 'entry_lyra',
    title: 'Lyra',
    content: 'Lyra listens for old bells.',
    word_count: 5,
    scene_count: 0,
    last_saved_at: null,
  };

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Assistant Project', path: '/tmp/assistant-project' }}
      workspace={workspace}
      activeDocument={worldEntryDocument}
      documentTitle="Lyra"
      documentContent="Lyra listens for old bells."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onAskAssistant={onAskAssistant}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = container.querySelector('.context');

  expect(rightPanel).not.toBeNull();
  expect(within(rightPanel as HTMLElement).getByText('Lyra')).toBeInTheDocument();

  fireEvent.change(within(rightPanel as HTMLElement).getByLabelText('Ask assistant'), {
    target: { value: 'What should this entry emphasize?' },
  });
  fireEvent.click(within(rightPanel as HTMLElement).getByRole('button', { name: 'Ask' }));

  expect(onAskAssistant).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: 'world-entry',
      documentId: 'entry_lyra',
      question: 'What should this entry emphasize?',
      conversationTurns: [],
      loadedDocument: {
        storyId: 'world-entry',
        documentId: 'entry_lyra',
        title: 'Lyra',
        content: 'Lyra listens for old bells.',
        wordCount: 5,
        sceneCount: 0,
      },
    }),
  );
  expect(await screen.findByText('Lean into the bell-listener detail.')).toBeInTheDocument();
});
