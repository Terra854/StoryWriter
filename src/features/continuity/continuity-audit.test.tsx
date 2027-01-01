/**
 * Tests Continuity audit behavior for the continuity feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app continuity review frontend behavior for Continuity Audit.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ContinuityAuditView } from './continuity-audit';
import { continuityReviewNote } from './continuity-proof';
import {
  buildContinuityAuditInput,
  continuityAuditCanRun,
  continuityAuditIssueCounts,
  continuityAuditIssueSeverityLabel,
  requestedContinuityDocumentCount,
} from './continuity-audit.store';
import type { ContinuityAuditResponse } from './continuity-audit.types';

/**
 * Stores the active Document value used by the Continuity audit workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Lyra leaves the Citadel.',
  word_count: 4,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the audit Response value used by the Continuity audit workflow.
 */
const auditResponse: ContinuityAuditResponse = {
  parsed_response: {
    workflow: 'continuity_audit',
    status: 'success',
    user_visible_text: 'Found one issue.',
    proposed_actions: [],
    metadata: {},
    warnings: [],
    errors: [],
  },
  prepared_request: {
    workflow: 'continuity_audit',
    instruction_template_id: 'continuity-audit-v1',
    active_document: {
      story_id: 'story-main',
      document_id: 'chapter-1',
      title: 'Chapter 1',
      excerpt: 'Lyra leaves the Citadel.',
      word_count: 4,
      scene_count: 1,
    },
    worldbuilding_catalog: [
      {
        id: 'world-entry:entry_lyra',
        entry_id: 'entry_lyra',
        title: 'Lyra',
        category_id: 'cat_character',
        category_name: 'Character',
        status: 'canon',
        aliases: [],
        summary: 'Lyra never leaves.',
        pinned: true,
        timeline_hints: [],
      },
    ],
    context_plan: {
      id: 'context_plan_chapter-1_continuity_audit',
      workflow: 'continuity_audit',
      included: [],
      excluded: [],
      truncated: [],
      estimated_input_tokens: 42,
      limit: 32768,
    },
    context_candidates: [],
    messages: [],
  },
  retrieval_steps: [
    {
      pass_number: 1,
      requested_documents: [
        {
          story_id: 'world-entry',
          document_id: 'entry_lyra',
          title: 'Lyra',
          document_type: 'world_entry',
          reason: 'Check Lyra.',
          resolution: 'added',
        },
      ],
      continued: true,
    },
  ],
  route_mode: 'decomposed',
  route_reason: 'Model profile enables large-task decomposition for continuity_audit.',
  phase_trace: [
    {
      phase: 'catalog',
      status: 'success',
      summary: 'Prepared 1 worldbuilding catalog item(s).',
      pass_number: 1,
      bounded_target: '2 manuscript sections',
      task_elapsed_seconds: 2,
      overall_elapsed_seconds: 2,
    },
  ],
  issues: [
    {
      id: 'issue_lyra',
      document_id: 'chapter-1',
      range: { start: 0, end: 24 },
      severity: 'Warning',
      message: 'Lyra leaves despite loaded context saying she never leaves.',
      related_entry_ids: ['entry_lyra'],
      related_fact_ids: [],
      suggested_action: 'Clarify the exception.',
      suggested_edit: {
        original_text: 'Lyra leaves the Citadel.',
        replacement_text: 'Lyra stays within the Citadel.',
        review_mode: 'replace',
      },
      status: 'open',
    },
    {
      id: 'issue_premise',
      document_id: 'chapter-1',
      range: null,
      severity: 'High',
      message: 'The chapter premise depends on Lyra leaving the Citadel.',
      related_entry_ids: ['entry_lyra'],
      related_fact_ids: [],
      suggested_action: 'Delete or rebuild the chapter unless this is an intentional canon change.',
      status: 'open',
    },
  ],
  workspace: {
    project_id: 'project-1',
    project_name: 'Continuity Project',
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
};

/**
 * Covers the behavior where the app builds continuity audit input from the active loaded manuscript.
 */
it('builds continuity audit input from the active loaded manuscript', () => {
  expect(buildContinuityAuditInput(activeDocument)).toEqual({
    storyId: 'story-main',
    documentId: 'chapter-1',
    loadedDocument: {
      storyId: 'story-main',
      documentId: 'chapter-1',
      title: 'Chapter 1',
      content: 'Lyra leaves the Citadel.',
      wordCount: 4,
      sceneCount: 1,
    },
  });
  expect(continuityAuditCanRun(activeDocument)).toBe(true);
  expect(continuityAuditCanRun({ ...activeDocument, story_id: 'world-entry' })).toBe(false);
});

/**
 * Covers the behavior where the app standardizes continuity issue severity buckets.
 */
it('standardizes continuity issue severity buckets', () => {
  const issues = [
    { ...auditResponse.issues[0], id: 'issue-high', severity: 'High' as const },
    { ...auditResponse.issues[0], id: 'issue-warning', severity: 'Warning' as const },
    { ...auditResponse.issues[0], id: 'issue-info', severity: 'Info' as const },
  ];

  expect(continuityAuditIssueCounts(issues)).toMatchObject({
    high: 1,
    warning: 1,
    info: 1,
  });
  expect(continuityAuditIssueSeverityLabel('High')).toBe('High');
  expect(continuityAuditIssueSeverityLabel('Warning')).toBe('Warning');
  expect(continuityAuditIssueSeverityLabel('Info')).toBe('Info');
});

/**
 * Covers the behavior where the app renders issues and model-requested source trace.
 */
it('renders issues and model-requested source trace', () => {
  const verified = {
    ...auditResponse.issues[0],
    story_id: 'story-main',
    verification: 'verified' as const,
    claim_kind: 'record_conflict' as const,
    suggested_edit: { ...auditResponse.issues[0].suggested_edit!, range: { start: 0, end: 24 } },
    evidence: [
      {
        source: {
          project_id: 'project-1',
          kind: 'manuscript' as const,
          story_id: 'story-main',
          document_id: 'chapter-1',
        },
        version: 'v',
        field: 'body',
        start: 0,
        end: 24,
        quote: activeDocument.content,
        before: '',
        after: '',
        title: 'Chapter 1',
        story_name: 'Story',
      },
      {
        source: {
          project_id: 'project-1',
          kind: 'world_entry' as const,
          story_id: null,
          document_id: 'entry_lyra',
        },
        version: 'w',
        field: 'body',
        start: 0,
        end: 30,
        quote: 'Lyra never leaves the Citadel.',
        before: '',
        after: '',
        title: 'Lyra',
        story_name: null,
      },
    ],
  };
  const onRun = vi.fn();
  const onStageIssueEdit = vi.fn();
  const onStageAllIssueEdits = vi.fn();
  const onUpdateIssueState = vi.fn();

  render(
    <ContinuityAuditView
      activeDocument={activeDocument}
      result={{ ...auditResponse, issues: [verified, auditResponse.issues[1]] }}
      onRun={onRun}
      onStageIssueEdit={onStageIssueEdit}
      onStageAllIssueEdits={onStageAllIssueEdits}
      onUpdateIssueState={onUpdateIssueState}
    />,
  );

  expect(screen.getByText('Continuity')).toBeInTheDocument();
  expect(screen.getByText('Requested sources')).toBeInTheDocument();
  expect(screen.getByText('Route')).toBeInTheDocument();
  expect(screen.getByText('Decomposed')).toBeInTheDocument();
  expect(screen.getByText('Prepared 1 worldbuilding catalog item(s).')).toBeInTheDocument();
  expect(screen.queryByText('entry_lyra')).not.toBeInTheDocument();
  expect(screen.queryByText('Lyra')).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Requested sources/ }));
  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(
    screen.getAllByText('Lyra leaves despite loaded context saying she never leaves.'),
  ).toHaveLength(1);
  expect(
    screen.getAllByText('The chapter premise depends on Lyra leaving the Citadel.'),
  ).toHaveLength(1);
  expect(screen.queryByText('Entry')).not.toBeInTheDocument();
  expect(screen.queryByText('Fact')).not.toBeInTheDocument();
  expect(screen.getByText('Findings')).toBeInTheDocument();
  expect(screen.getByText('2 to review')).toBeInTheDocument();
  expect(screen.getAllByText('Model interpretation')).toHaveLength(2);
  expect(screen.getByText(/Quotations match the sources/)).toBeVisible();
  expect(screen.getAllByText('High').length).toBeGreaterThanOrEqual(1);
  expect(screen.getByText('Warning')).toBeInTheDocument();
  expect(screen.getByText('Clarify the exception.')).toBeInTheDocument();
  expect(
    screen.getByText('Delete or rebuild the chapter unless this is an intentional canon change.'),
  ).toBeInTheDocument();
  expect(screen.queryByText('Edit requests')).not.toBeInTheDocument();
  expect(screen.queryByText('Suggested edits')).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Preview all diffs' }));
  expect(onStageAllIssueEdits).toHaveBeenCalledWith([verified]);
  fireEvent.click(screen.getByRole('button', { name: 'View diff in manuscript' }));
  expect(onStageIssueEdit).toHaveBeenCalledWith(verified);
  fireEvent.click(screen.getAllByRole('button', { name: 'Resolve' })[0]);
  expect(onUpdateIssueState).toHaveBeenCalledWith(verified, 'resolved');
  fireEvent.click(screen.getAllByRole('button', { name: 'Ignore' })[0]);
  expect(onUpdateIssueState).toHaveBeenCalledWith(verified, 'ignored');
  fireEvent.click(screen.getAllByRole('button', { name: 'Plan revision' })[0]);
  expect(onUpdateIssueState).toHaveBeenCalledWith(verified, 'planned_revision');
  expect(continuityReviewNote(verified)).toBe('Model interpretation for review — ' + verified.message);
  expect(continuityReviewNote(verified)).not.toContain(verified.suggested_action);
  expect(screen.queryByText('Lyra stays within the Citadel.')).not.toBeInTheDocument();
  expect(requestedContinuityDocumentCount(auditResponse)).toBe(1);

  fireEvent.click(screen.getByRole('button', { name: 'Run audit' }));
  expect(onRun).toHaveBeenCalled();
});

/** The shell may refresh the selected model without losing the current audit view. */
it('offers a direct model check and prevents an audit until the profile is ready', () => {
  const onRun = vi.fn();
  const onCheckModel = vi.fn();
  const props = { activeDocument, onRun, onCheckModel, modelLabel: 'Local model' };
  const view = render(
    <ContinuityAuditView {...props} readinessMessage="Test this model before running an audit." />,
  );
  expect(screen.getByText('Model · Local model')).toBeVisible();
  expect(screen.getByRole('status')).toHaveTextContent('Test this model');
  const run = screen.getByRole('button', { name: 'Run audit' });
  expect(run).toBeDisabled();
  fireEvent.click(run);
  fireEvent.click(screen.getByRole('button', { name: 'Check model profile' }));
  expect(onCheckModel).toHaveBeenCalledOnce();
  expect(onRun).not.toHaveBeenCalled();
  view.rerender(<ContinuityAuditView {...props} />);
  expect(screen.queryByRole('button', { name: 'Check model profile' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Run audit' }));
  expect(onRun).toHaveBeenCalledOnce();
});

/**
 * Covers the behavior where the app shows progress while continuity audit is running.
 */
it('shows progress while continuity audit is running', () => {
  render(
    <ContinuityAuditView
      activeDocument={activeDocument}
      result={null}
      loading
      onRun={vi.fn()}
      onStageAllIssueEdits={vi.fn()}
    />,
  );

  expect(screen.queryByRole('status')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Audit in progress' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Preview all diffs' })).toBeDisabled();
});

/**
 * Covers the behavior where the app retains the audit completed reply when no issues are returned.
 */
it('retains the audit completed reply when no issues are returned', () => {
  render(
    <ContinuityAuditView
      activeDocument={activeDocument}
      result={{
        ...auditResponse,
        issues: [],
        parsed_response: {
          ...auditResponse.parsed_response,
          user_visible_text: 'The audit completed after checking Yuzuki and Bell-Moon Theatre.',
        },
      }}
      onRun={vi.fn()}
    />,
  );

  expect(screen.getByText('Audit completed')).toBeInTheDocument();
  expect(
    screen.getByText('The audit completed after checking Yuzuki and Bell-Moon Theatre.'),
  ).toBeInTheDocument();
});

/**
 * Covers the behavior where the app does not display raw recovered tool-call markup as audit prose.
 */
it('does not display raw recovered tool-call markup as audit prose', () => {
  render(
    <ContinuityAuditView
      activeDocument={activeDocument}
      result={{
        ...auditResponse,
        issues: [],
        parsed_response: {
          ...auditResponse.parsed_response,
          user_visible_text:
            '<|tool_call>call:request_context_documents{document_ids:[world-entry:entry_lyra]}',
        },
      }}
      onRun={vi.fn()}
    />,
  );

  expect(screen.queryByText(/tool_call/)).not.toBeInTheDocument();
  expect(
    screen.getByText(
      'Requested source documents were checked and no continuity issues were returned.',
    ),
  ).toBeInTheDocument();
});

/** A writer can jump to a later citation without creating another finding. */
it('navigates to either cited passage of the same contradiction', () => {
  const onSelectIssue = vi.fn();
  const evidence = {
    issue_lyra: [
      { section_id: 'manuscript', start: 0, end: 4 },
      { section_id: 'manuscript', start: 16, end: 23 },
    ],
  };
  render(
    <ContinuityAuditView
      activeDocument={activeDocument}
      result={{ ...auditResponse, coverage: { completed: ['manuscript'], missing: [], evidence } }}
      onRun={vi.fn()}
      onSelectIssue={onSelectIssue}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Show passage 2 in manuscript' }));
  expect(onSelectIssue).toHaveBeenCalledWith('issue_lyra', 16);
});

/** Missing sections must remain visible even if the provider claimed a clean result. */
it('announces incomplete coverage and suppresses a clean summary', () => {
  const partial = {
    ...auditResponse,
    issues: [],
    retrieval_steps: [],
    parsed_response: {
      ...auditResponse.parsed_response,
      status: 'partial',
      user_visible_text: 'No issues found.',
    },
    coverage: { completed: ['section-1'], missing: ['section-2', 'section-3'], evidence: {} },
  };
  render(<ContinuityAuditView activeDocument={activeDocument} result={partial} onRun={vi.fn()} />);
  expect(screen.getByRole('status')).toHaveTextContent(/incomplete.*section-2.*section-3/i);
  expect(screen.queryByText(/no (continuity )?issues found/i)).not.toBeInTheDocument();
});

/** An unavailable audit is not a completed review of the manuscript. */
it('announces an audit that could not start', () => {
  const unavailable = {
    ...auditResponse,
    issues: [],
    retrieval_steps: [],
    parsed_response: {
      ...auditResponse.parsed_response,
      status: 'not_run',
      user_visible_text: 'No model configured.',
    },
  };
  render(
    <ContinuityAuditView activeDocument={activeDocument} result={unavailable} onRun={vi.fn()} />,
  );
  expect(screen.getByRole('status')).toHaveTextContent(/audit did not run/i);
  expect(screen.queryByText(/no (continuity )?issues found/i)).not.toBeInTheDocument();
});

/** Even an older verified label cannot turn a bare target into an authorized change. */
it.each(['verified', 'unverified'] as const)(
  'locates a %s single passage without offering to act',
  (verification) => {
    const issue = {
      ...auditResponse.issues[0],
      verification,
      story_id: activeDocument.story_id,
      claim_kind: 'record_conflict' as const,
      evidence: [
        {
          source: {
            project_id: 'p',
            kind: 'manuscript' as const,
            story_id: activeDocument.story_id,
            document_id: 'chapter-1',
          },
          field: 'body',
          version: 'v',
          start: 0,
          end: 24,
          quote: activeDocument.content,
          before: '',
          after: '',
          title: 'Opening',
          story_name: null,
        },
      ],
    };
    const select = vi.fn();
    render(
      <ContinuityAuditView
        activeDocument={activeDocument}
        result={{ ...auditResponse, issues: [issue] }}
        onRun={vi.fn()}
        onStageIssueEdit={vi.fn()}
        onStageAllIssueEdits={vi.fn()}
        onSelectIssue={select}
        onUpdateIssueState={vi.fn()}
      />,
    );
    expect(screen.getByText(/Passage located/)).toBeVisible();
    fireEvent.click(screen.getByRole('button', { name: 'Show in manuscript' }));
    expect(select).toHaveBeenCalledWith(issue.id, 0);
    expect(screen.getByRole('button', { name: 'View diff in manuscript' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Resolve' })).toBeDisabled();
  },
);

/** A supporting source is navigable separately and can invalidate the entire proposed action. */
it.each(['verified', 'disputed', 'unverified'] as const)(
  'protects %s cross-source findings from unsafe action',
  (verification) => {
    const anchor = {
      source: {
        project_id: 'p',
        kind: 'manuscript' as const,
        story_id: 'b',
        document_id: 'chapter-1',
      },
      field: 'body',
      version: 'v',
      start: 0,
      end: 4,
      quote: 'Lyra',
      before: '',
      after: ' leaves.',
      title: 'Opening',
      story_name: 'Second',
    };
    const issue = {
      ...auditResponse.issues[0],
      verification,
      evidence: verification === 'unverified' ? [] : [anchor],
    };
    const onOpenCitation = vi.fn();
    render(
      <ContinuityAuditView
        activeDocument={activeDocument}
        result={{ ...auditResponse, issues: [issue] }}
        onRun={vi.fn()}
        onStageIssueEdit={vi.fn()}
        onStageAllIssueEdits={vi.fn()}
        onUpdateIssueState={vi.fn()}
        onOpenCitation={onOpenCitation}
        staleIssueIds={verification === 'verified' ? [issue.id] : []}
      />,
    );
    expect(screen.getByRole('button', { name: 'Preview all diffs' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'View diff in manuscript' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Ignore' })).toBeDisabled();
    if (verification === 'unverified')
      expect(
        screen.queryByRole('button', { name: /Show.*passage|Show in manuscript/ }),
      ).not.toBeInTheDocument();
    else if (verification === 'verified')
      expect(screen.getByText(/evidence changed/i)).toBeInTheDocument();
    else {
      fireEvent.click(screen.getByRole('button', { name: /Second.*Opening/ }));
      expect(onOpenCitation).toHaveBeenCalledWith(anchor);
    }
  },
);

/** Replay the two ferry interpretations from manual evaluation without contacting a model. */
it.each(['direct', 'decomposed'])(
  'keeps both ferry passages reviewable when the %s audit changes its interpretation',
  (route_mode) => {
    const current = 'At nine Mara took the key from her pocket and unlocked the iron gate.';
    const stored = 'At dawn Mara locked the only key in the vault, sealed until noon.';
    const carried = 'At dawn Mara pocketed the only key and sealed the empty vault until noon.';
    const account = (quote: string, start: number) => ({
      source: {
        project_id: 'p',
        kind: 'manuscript' as const,
        story_id: activeDocument.story_id,
        document_id: activeDocument.document_id,
      },
      title: 'Ferry',
      story_name: 'Harbor',
      field: 'body',
      version: 'v',
      start,
      end: start + quote.length,
      quote,
      before: '',
      after: '',
    });
    const onPlan = vi.fn();
    const onOpen = vi.fn();
    const show = (earlier: string) => {
      const target = account(current, earlier.length + 2);
      const range = { start: target.start, end: target.end };
      return (
        <ContinuityAuditView
          activeDocument={{ ...activeDocument, content: earlier + '\n\n' + current }}
          onRun={vi.fn()}
          onOpenCitation={onOpen}
          onUpdateIssueState={onPlan}
          onStageAllIssueEdits={vi.fn()}
          result={{
            ...auditResponse,
            route_mode,
            issues: [{
              id: 'key',
              story_id: activeDocument.story_id,
              document_id: activeDocument.document_id,
              range,
              verification: 'verified',
              claim_kind: 'internal_contradiction',
              severity: earlier === stored ? 'High' : 'Info',
              message: earlier === stored ? 'The key cannot be in both places.' : 'Are the vault and gate different objects?',
              related_fact_ids: [],
              status: 'open',
              evidence: [target, account(earlier, 0)],
            }],
          }}
        />
      );
    };
    const view = render(show(stored));
    expect(screen.getByText('Model interpretation')).toBeVisible();
    expect(screen.getByText('The key cannot be in both places.')).toBeVisible();
    expect(screen.getAllByText('Verified passage')).toHaveLength(2);
    view.rerender(show(carried));
    expect(screen.queryByText('The key cannot be in both places.')).toBeNull();
    expect(screen.getByText('Are the vault and gate different objects?')).toBeVisible();
    expect(screen.getAllByText('Verified passage')).toHaveLength(2);
    fireEvent.click(screen.getByRole('button', { name: /Open source 2/ }));
    expect(onOpen).toHaveBeenCalledWith(account(carried, 0));
    expect(screen.queryByRole('button', { name: 'View diff in manuscript' })).toBeNull();
    expect(screen.getByRole('button', { name: 'Preview all diffs' })).toBeDisabled();
    expect(onPlan).not.toHaveBeenCalled();
  },
);

/** Even a supported change needs a fresh decision after each rerun. */
it('requires a fresh choice for both preview routes and rejects invented wording', () => {
  const show = vi.fn(),
    all = vi.fn();
  const view = (original: string, replacement: string, other: string) => {
    const anchor = (quote: string, start: number) => ({
      quote,
      start,
      end: start + quote.length,
      source: {
        kind: 'manuscript' as const,
        document_id: 'chapter-1',
        story_id: 'story-main',
        project_id: 'one',
      },
      version: '1',
      field: 'body',
      title: 'One',
      story_name: null,
      before: '',
      after: '',
    });
    const range = { start: 0, end: original.length };
    const issue = {
      ...auditResponse.issues[0],
      story_id: 'story-main',
      claim_kind: 'internal_contradiction' as const,
      verification: 'verified' as const,
      range,
      related_entry_ids: [],
      evidence: [anchor(original, 0), anchor(other, 100)],
      suggested_edit: {
        ...auditResponse.issues[0].suggested_edit!,
        original_text: original,
        replacement_text: replacement,
        range,
      },
    };
    return (
      <ContinuityAuditView
        activeDocument={activeDocument}
        result={{ ...auditResponse, issues: [issue] }}
        onRun={vi.fn()}
        onStageIssueEdit={show}
        onStageAllIssueEdits={all}
      />
    );
  };
  const safe = () => view('It was red.', 'It was blue.', 'The lantern was blue.');
  const { rerender } = render(safe());
  const preview = () => screen.getByRole('button', { name: 'View diff in manuscript' });
  const bulk = () => screen.getByRole('button', { name: 'Preview all diffs' });
  expect(preview()).toBeDisabled();
  expect(bulk()).toBeDisabled();
  fireEvent.change(screen.getByRole('combobox', { name: /Which account/ }), {
    target: { value: '2' },
  });
  fireEvent.click(preview());
  fireEvent.click(bulk());
  expect(show).toHaveBeenCalledOnce();
  expect(all).toHaveBeenCalledOnce();
  rerender(safe());
  expect(preview()).toBeDisabled();
  for (const row of [
    ['Learned on Tuesday', 'Learned on Monday morning', 'He knew it Monday evening.'],
    ['her only violin', 'her favorite violin', 'She played that violin in 1920.'],
  ]) {
    rerender(view(row[0], row[1], row[2]));
    expect(screen.getByText(/Correction withheld/)).toBeVisible();
    expect(preview()).toBeDisabled();
    expect(bulk()).toBeDisabled();
  }
});
