/**
 * Covers the Large task decomposition workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { verifiedContinuity } from '../fixtures/verified-continuity';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import fixture from '../fixtures/large-task-decomposition.json';
import { renderApp } from './renderApp';

afterEach(() => vi.restoreAllMocks());

/**
 * Covers the behavior where the app routes a decomposition-enabled profile through decomposed continuity audit traces.
 */
it('routes a decomposition-enabled profile through decomposed continuity audit traces', async () => {
  const { finding, bridge } = verifiedContinuity(fixture.workspace, fixture.activeDocument);
  const issue = { ...fixture.decomposedAuditResponse.issues[0], ...finding };
  const onRunContinuityAudit = vi
    .fn()
    .mockResolvedValue({ ...fixture.decomposedAuditResponse, issues: [issue] });
  const onUpdateContinuityIssueState = vi.fn().mockResolvedValue({});
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={fixture.project}
      workspace={fixture.workspace}
      activeDocument={fixture.activeDocument}
      documentTitle={fixture.activeDocument.title}
      documentContent={fixture.activeDocument.content}
      modelProfiles={[fixture.profiles.decomposed]}
      activeModelProfileId={fixture.profiles.decomposed.id}
      onRunContinuityAudit={onRunContinuityAudit}
      onUpdateContinuityIssueState={onUpdateContinuityIssueState}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Continuity' }));
  const panel = container.querySelector('.continuity-audit-panel') as HTMLElement;
  fireEvent.click(within(panel).getByRole('button', { name: 'Run audit' }));

  await waitFor(() => expect(onRunContinuityAudit).toHaveBeenCalledTimes(1));
  expect(onRunContinuityAudit).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: fixture.activeDocument.story_id,
      documentId: fixture.activeDocument.document_id,
      loadedDocument: expect.objectContaining({
        content: fixture.activeDocument.content,
      }),
    }),
  );
  expect(await within(panel).findByText('Decomposed')).toBeInTheDocument();
  expect(
    within(panel).getByText(
      'Prepared 1 worldbuilding catalog item(s) and 0 loaded context item(s).',
    ),
  ).toBeInTheDocument();
  expect(
    within(panel).getByText(
      'Lyra leaves the Citadel despite canon context saying she never leaves.',
    ),
  ).toBeInTheDocument();

  fireEvent.click(within(panel).getByRole('button', { name: 'Resolve' }));
  await waitFor(() =>
    expect(onUpdateContinuityIssueState).toHaveBeenCalledWith(
      fixture.activeDocument.document_id,
      issue,
      'resolved',
      [
        expect.objectContaining({
          storyId: fixture.activeDocument.story_id,
          documentId: fixture.activeDocument.document_id,
          content: fixture.activeDocument.content,
        }),
      ],
    ),
  );
  expect(bridge).toHaveBeenCalledWith('validate_story_evidence', {
    request: expect.objectContaining({
      project_path: fixture.workspace.root_path,
      anchors: finding.evidence,
      dependencies: finding.dependencies,
    }),
  });
  expect(await within(panel).findByText('1 hidden')).toBeInTheDocument();
  expect(
    within(panel).getByText(
      'Resolved, ignored, or planned findings are hidden from active warnings.',
    ),
  ).toBeInTheDocument();
});

/**
 * Covers the behavior where the app keeps decomposition-disabled profiles on the direct continuity audit route.
 */
it('keeps decomposition-disabled profiles on the direct continuity audit route', async () => {
  const onRunContinuityAudit = vi.fn().mockResolvedValue(fixture.directAuditResponse);
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={fixture.project}
      workspace={fixture.workspace}
      activeDocument={fixture.activeDocument}
      documentTitle={fixture.activeDocument.title}
      documentContent={fixture.activeDocument.content}
      modelProfiles={[fixture.profiles.direct]}
      activeModelProfileId={fixture.profiles.direct.id}
      onRunContinuityAudit={onRunContinuityAudit}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Continuity' }));
  const panel = container.querySelector('.continuity-audit-panel') as HTMLElement;
  fireEvent.click(within(panel).getByRole('button', { name: 'Run audit' }));

  expect(await within(panel).findByText('Direct')).toBeInTheDocument();
  expect(
    within(panel).getByText('Model profile has large-task decomposition disabled.'),
  ).toBeInTheDocument();
  expect(
    within(panel).queryByText(
      'Prepared 1 worldbuilding catalog item(s) and 0 loaded context item(s).',
    ),
  ).not.toBeInTheDocument();
});

/** A supporting note may change without touching the active editor or its visible quotes. */
it('rechecks an external supporting note before recording a decomposed decision', async () => {
  const { finding, changeNote } = verifiedContinuity(fixture.workspace, fixture.activeDocument);
  const issue = { ...fixture.decomposedAuditResponse.issues[0], ...finding };
  const onUpdateContinuityIssueState = vi.fn();
  renderApp(
    <StoryWriterWorkspace
      project={fixture.project}
      workspace={fixture.workspace}
      activeDocument={fixture.activeDocument}
      documentTitle={fixture.activeDocument.title}
      documentContent={fixture.activeDocument.content}
      modelProfiles={[fixture.profiles.decomposed]}
      activeModelProfileId={fixture.profiles.decomposed.id}
      onRunContinuityAudit={async () => ({ ...fixture.decomposedAuditResponse, issues: [issue] })}
      onUpdateContinuityIssueState={onUpdateContinuityIssueState}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Continuity' }));
  fireEvent.click(screen.getByRole('button', { name: 'Run audit' }));
  const resolve = await screen.findByRole('button', { name: 'Resolve' });
  expect(resolve).toBeEnabled();
  changeNote();
  fireEvent.click(resolve);
  expect(
    await screen.findByText(/Evidence changed. Run the audit again before acting/),
  ).toBeInTheDocument();
  expect(resolve).toBeDisabled();
  expect(onUpdateContinuityIssueState).not.toHaveBeenCalled();
});
