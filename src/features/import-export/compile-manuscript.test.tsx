/** Review the actual compilation dialog with isolated desktop responses and editor versions. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import {
  createOpenDocumentTab,
  updateOpenDocumentTab,
} from '../editor/multiple-document-tabs.store';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { CompileManuscriptDialog } from './compile-manuscript';
import { runPublishing } from './publishing-job';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
vi.mock('./publishing-job', () => ({ runPublishing: vi.fn() }));
vi.mock('./pdf-preview', () => ({
  PdfPreview: ({ data, onReady }: { data: string; onReady: (ok: boolean) => void }) => (
    <button onClick={() => onReady(true)}>PDF bytes {data}</button>
  ),
}));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));

/** The duplicate chapter ID in the other story must never participate in this selection. */
const workspace = {
  project_id: 'p',
  root_path: 'root',
  active_story_id: 'one',
  stories: [
    { id: 'one', name: 'Harbor' },
    { id: 'two', name: 'Delta' },
  ],
  documents: [
    {
      id: 'a',
      story_id: 'one',
      title: 'Alpha',
      status: 'draft',
      display_order: 2,
      word_count: 5,
      scene_count: 1,
    },
    {
      id: 'z',
      story_id: 'one',
      title: 'Zulu',
      status: 'final',
      display_order: 1,
      word_count: 7,
      scene_count: 2,
    },
    {
      id: 'a',
      story_id: 'two',
      title: 'Other story',
      status: 'draft',
      display_order: 1,
      word_count: 6,
      scene_count: 1,
    },
  ],
} as ProjectWorkspace;
const profile = {
  title: 'Harbor',
  byline: '',
  rights: '',
  language: 'en',
  dedication: '',
  front: '',
  back: '',
  presets: [],
  layout: {
    numbering: 'none',
    start: 1,
    show_titles: true,
    indent: false,
    spacing: 6,
    separator: '* * *',
    chapter_break: true,
    page_size: 'book',
    font_size: 12,
    header: true,
  },
};
const props = { projectPath: 'root', workspace, tabs: [], onClose: vi.fn(), onSaveAll: vi.fn() };
const result = {
  token: 'review-1',
  public_title: 'Harbor',
  styles: [],
  preview: 'Reviewed prose.',
  pdf: null,
  words: 12,
  chapters: 2,
  warnings: [],
};
const run = vi.mocked(runPublishing);
const invoke = vi.mocked(invokeCommand);
/** Wait for the asynchronous story-specific profile, leaving no enabled action during loading. */
async function ready() {
  await waitFor(() =>
    expect(screen.getByRole('button', { name: /^Review (manuscript|saved copy)$/ })).toBeEnabled(),
  );
}
/** Select a visible action as a keyboard user would. */
function click(name: string | RegExp) {
  fireEvent.click(screen.getByRole('button', { name }));
}
/** Drive the actual labeled controls so their accessible names stay covered. */
function change(name: string, value: string) {
  fireEvent.change(screen.getByLabelText(name), { target: { value } });
}
beforeEach(() => {
  vi.resetAllMocks();
  invoke.mockImplementation(async (command, args) => {
    if (command === 'read_story_scenes')
      return { chapters: [{ id: 'z', version: 'disk-v', body: 'First part.\r\n---\r\nEnding.' }] };
    if (command === 'save_publication_profile')
      return { profile: (args?.request as { profile: unknown }).profile, version: 'new' };
    if (command === 'load_publication_profile') return { profile, version: 'old' };
    return null;
  });
  run.mockImplementation(async (name) =>
    name === 'review_manuscript' ? result : { path: 'out/Harbor.md' },
  );
});

it('reviews scoped ordered chapters and versioned scenes, then publishes only the approved artifact', async () => {
  render(<CompileManuscriptDialog {...props} />);
  await ready();
  expect(screen.queryByText('Other story')).toBeNull();
  click('Move Alpha up');
  click('Choose scenes for Zulu');
  fireEvent.click(await screen.findByRole('checkbox', { name: /Scene 1.*First part/ }));
  click('Review manuscript');
  expect(await screen.findByText('Reviewed prose.')).toBeVisible();
  expect(run.mock.calls[0][1]).toMatchObject({
    story_id: 'one',
    project_id: 'p',
    project_path: 'root',
    format: 'md',
    chapters: [
      { id: 'a', version: null, scenes: null },
      { id: 'z', version: 'disk-v', scenes: [1] },
    ],
  });
  change('Destination folder', 'out');
  click('Publish Markdown');
  expect(await screen.findByText(/out\/Harbor.md/)).toBeVisible();
  expect(run.mock.calls[1][1]).toEqual({
    project_id: 'p',
    project_path: 'root',
    parent: 'out',
    name: 'Harbor.md',
    token: 'review-1',
  });
});

it.each(['md', 'txt', 'docx', 'epub', 'pdf'])(
  'uses only the reviewed public title for the %s file suggestion',
  async (format) => {
    render(<CompileManuscriptDialog {...props} />);
    await ready();
    change('Format', format);
    click('Book details');
    change('Book title', '[Harbor](file:///PRIVATE/notes.md) <!-- PRIVATE -->');
    run.mockResolvedValueOnce({ ...result, pdf: format === 'pdf' ? 'pages' : null });
    click('Review manuscript');
    expect(await screen.findByLabelText('New file name')).toHaveValue('Harbor.' + format);
    change('New file name', 'Chosen.' + format);
    expect(screen.getByLabelText('New file name')).toHaveValue('Chosen.' + format);
  },
);

it.each(['docx', 'epub'])(
  'renders approved %s styles across preview pages without interpreting HTML',
  async (format) => {
    render(<CompileManuscriptDialog {...props} />);
    await ready();
    change('Format', format);
    const prefix = '🌊' + 'x'.repeat(32764);
    const styled = { heading: 0, bold: true, italic: false, strike: true, code: false };
    run.mockResolvedValueOnce({
      ...result,
      preview: prefix + 'ABCD<secret>',
      styles: [
        { ...styled, start: prefix.length, end: prefix.length + 4 },
        { ...styled, start: prefix.length + 4, end: prefix.length + 12, strike: false, code: true },
      ],
    });
    click('Review manuscript');
    expect(await screen.findByText('AB', { selector: 'strong s' })).toBeVisible();
    click('Next section');
    expect(screen.getByText('CD', { selector: 'strong s' })).toBeVisible();
    expect(screen.getByText('<secret>', { selector: 'strong code' })).toBeVisible();
    expect(document.querySelector('secret')).toBeNull();
  },
);

it.each(['CON', 'Lpt1.txt', '...', ''])(
  'uses a neutral name for unsafe public title %s',
  async (title) => {
    render(<CompileManuscriptDialog {...props} />);
    await ready();
    run.mockResolvedValueOnce({ ...result, public_title: title });
    click('Review manuscript');
    expect(await screen.findByLabelText('New file name')).toHaveValue('Manuscript.md');
  },
);

it('requires an explicit saved-copy decision and revokes it when a selected draft changes', async () => {
  const tab = createOpenDocumentTab({
    storyId: 'one',
    documentId: 'a',
    content: 'Old',
    title: 'Alpha',
  });
  const tabs = updateOpenDocumentTab([tab], tab.id, { content: 'New' });
  const { rerender } = render(<CompileManuscriptDialog {...props} tabs={tabs} />);
  await ready();
  props.onSaveAll.mockResolvedValue(false);
  click('Save all');
  expect(await screen.findByRole('alert')).toHaveTextContent(/save/i);
  expect(run).not.toHaveBeenCalled();
  click('Review saved copy');
  expect(await screen.findByText('Reviewed prose.')).toBeVisible();
  expect(JSON.stringify(run.mock.calls[0][1])).not.toContain('New');
  rerender(
    <CompileManuscriptDialog
      {...props}
      tabs={updateOpenDocumentTab(tabs, tab.id, { content: 'Newer' })}
    />,
  );
  await waitFor(() => expect(screen.queryByText('Reviewed prose.')).toBeNull());
  expect(invoke).toHaveBeenCalledWith('discard_manuscript', { token: 'review-1' });
  expect(screen.queryByRole('button', { name: 'Publish Markdown' })).toBeNull();
});

it('stores only a named layout with the current profile and discards a review on format change', async () => {
  render(<CompileManuscriptDialog {...props} />);
  await ready();
  click('Book details');
  change('Byline', 'Author');
  click('Layout');
  change('Chapter numbering', 'roman');
  change('Preset name', 'First edition');
  click('Save preset');
  await waitFor(() =>
    expect(invoke).toHaveBeenCalledWith('save_publication_profile', {
      request: expect.objectContaining({
        version: 'old',
        story_id: 'one',
        profile: expect.objectContaining({
          byline: 'Author',
          presets: [{ name: 'First edition', layout: { ...profile.layout, numbering: 'roman' } }],
        }),
      }),
    }),
  );
  await ready();
  click('Review manuscript');
  expect(await screen.findByText('Reviewed prose.')).toBeVisible();
  change('Format', 'pdf');
  expect(screen.queryByText('Reviewed prose.')).toBeNull();
  run.mockResolvedValueOnce({ ...result, pdf: 'base64', warnings: ['Unsupported glyph.'] });
  click('Review manuscript');
  expect(await screen.findByText('PDF bytes base64')).toBeVisible();
  expect(screen.getByText('Unsupported glyph.')).toBeVisible();
  change('Destination folder', 'out');
  expect(screen.getByRole('button', { name: 'Publish PDF' })).toBeDisabled();
  fireEvent.click(screen.getByRole('checkbox', { name: /reviewed the warnings/i }));
  expect(screen.getByRole('button', { name: 'Publish PDF' })).toBeDisabled();
  click('PDF bytes base64');
  expect(screen.getByRole('button', { name: 'Publish PDF' })).toBeEnabled();
});

it('bounds chapter rows, rejects empty selection and ignores a cancelled late result', async () => {
  const many = {
    ...workspace,
    documents: Array.from({ length: 500 }, (_, index) => ({
      ...workspace.documents[0],
      id: String(index),
      title: 'Entry ' + index,
      display_order: index,
    })),
  };
  const { unmount } = render(<CompileManuscriptDialog {...props} workspace={many} />);
  await ready();
  expect(screen.getAllByRole('checkbox').length).toBeLessThan(60);
  click('Select none');
  expect(screen.getByRole('button', { name: 'Review manuscript' })).toBeDisabled();
  click('Select all');
  let resolve!: (v: unknown) => void;
  run.mockImplementationOnce(
    () =>
      new Promise((done) => {
        resolve = done;
      }),
  );
  click('Review manuscript');
  expect(screen.getByRole('status')).toHaveTextContent(/Preparing/);
  const signal = run.mock.calls[0][2];
  click('Cancel');
  expect(signal.aborted).toBe(true);
  await act(async () => resolve(result));
  expect(screen.queryByText('Reviewed prose.')).toBeNull();
  expect(invoke).toHaveBeenCalledWith('discard_manuscript', { token: 'review-1' });
  const panel = screen.getByRole('dialog');
  fireEvent(panel, new window.Event('cancel', { cancelable: true }));
  expect(props.onClose).toHaveBeenCalledTimes(1);
  unmount();
});

it('keeps other-story drafts out of scope and resets a reviewed edition on story switch', async () => {
  const tab = createOpenDocumentTab({
    storyId: 'two',
    documentId: 'a',
    title: 'Other story',
    content: 'Old',
  });
  const tabs = updateOpenDocumentTab([tab], tab.id, { content: 'Changed' });
  render(<CompileManuscriptDialog {...props} tabs={tabs} />);
  await ready();
  click('Review manuscript');
  expect(await screen.findByText('Reviewed prose.')).toBeVisible();
  change('Story', 'two');
  await ready();
  expect(screen.queryByText('Reviewed prose.')).toBeNull();
  expect(screen.getByRole('button', { name: 'Review saved copy' })).toBeVisible();
  expect(screen.getByText('Other story')).toBeVisible();
  expect(invoke).toHaveBeenCalledWith('discard_manuscript', { token: 'review-1' });
});

it('checks a clean open chapter against disk before allowing an explicit saved-copy review', async () => {
  const tab = createOpenDocumentTab({
    storyId: 'one',
    documentId: 'z',
    title: 'Zulu',
    content: 'Earlier',
    diskVersion: 'earlier',
  });
  render(<CompileManuscriptDialog {...props} tabs={[tab]} />);
  await ready();
  run.mockRejectedValueOnce('Zulu changed on disk.');
  click('Review manuscript');
  expect(await screen.findByRole('alert')).toHaveTextContent('Zulu changed on disk.');
  expect(run.mock.calls[0][1]).toMatchObject({
    chapters: [
      { id: 'z', version: 'earlier' },
      { id: 'a', version: null },
    ],
  });
  click('Review saved copy');
  expect(await screen.findByText('Reviewed prose.')).toBeVisible();
  expect(run.mock.calls[1][1]).toMatchObject({
    chapters: [
      { id: 'z', version: null },
      { id: 'a', version: null },
    ],
  });
});

it('mounts bounded plain-text preview sections without dropping Unicode or whitespace at the edges', async () => {
  const preview = 'A'.repeat(32767) + '💭' + 'B'.repeat(1300) + '\r\n  A last line.  \n';
  run.mockResolvedValueOnce({ ...result, preview });
  const { container } = render(<CompileManuscriptDialog {...props} />);
  await ready();
  change('Format', 'txt');
  click('Review manuscript');
  await screen.findByRole('button', { name: 'Publish Plain text' });
  const first = container.querySelector('pre')!.textContent!;
  expect(first.length).toBeLessThan(preview.length);
  expect(first.endsWith('💭'[0])).toBe(false);
  click('Next section');
  expect(first + container.querySelector('pre')!.textContent).toEqual(preview);
  click('Previous section');
  expect(container.querySelector('pre')!.textContent).toEqual(first);
});
