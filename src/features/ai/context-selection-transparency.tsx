/**
 * Renders the Context selection transparency interface for the ai feature. Components here
 * translate props and store state into author-facing controls.
 */
import {
  type ComponentRef,
  type ReactNode,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import {
  firstRequestBudget,
  manageCapture,
  sourceIdentity,
  type AiOperationSession,
  type PreviewBudget,
  type AiScope,
  type Source,
  type CaptureStatus,
} from './ai-operation';

import type { EvidenceAnchor, ScenePolicy, SourceKey } from '../search/story-memory.types';
import { ScenePolicyFields } from '../search/scene-policy';
import { orderedYear } from '../world/chronology';
import { SourceEvidence } from '../search/source-evidence';
import {
  contextPlanHasSelectableContext,
  contextPlanSummary,
} from './context-selection-transparency.store';
import type {
  ContextAssemblyItem,
  ContextAssemblyPlan,
} from './context-assembly-from-worldbuilding.types';

/** A label for each native request planner. Section counts describe targets, not a call limit. */
const phaseLabels: Record<NonNullable<PreviewBudget['phase']>, string> = {
  chat: 'Chat',
  contract: 'Rewrite plan',
  sections: 'Section plan',
  continuity: 'Continuity audit',
  continuity_section: 'Continuity section',
  continue: 'Continue from cursor',
  rewrite: 'Rewrite selection',
  expand: 'Expand selection',
  condense: 'Condense selection',
};

/**
 * Describes the Context Selection Transparency View Props shape used by the Context selection
 * transparency workflow.
 */
interface ContextSelectionTransparencyViewProps {
  plan: ContextAssemblyPlan | null | undefined;
}

/**
 * Renders or coordinates Context Selection Transparency View for the Context selection
 * transparency UI flow.
 */
export function ContextSelectionTransparencyView({ plan }: ContextSelectionTransparencyViewProps) {
  const [expanded, setExpanded] = useState(false);

  if (!plan) return null;

  const hasSelectableContext = contextPlanHasSelectableContext(plan);

  return (
    <section className="context-selection-transparency" aria-label="AI context used">
      <button
        type="button"
        className="context-selection-head"
        aria-expanded={expanded}
        onClick={() => setExpanded((current) => !current)}
      >
        <span>Context used</span>
        <span>
          {expanded ? 'Hide' : 'Show'} · {contextPlanSummary(plan)}
        </span>
      </button>
      {expanded && hasSelectableContext ? (
        <div className="context-selection-groups">
          <ContextSelectionGroup title="Included" items={plan.included} />
          <ContextSelectionGroup title="Truncated" items={plan.truncated} />
          <ContextSelectionGroup title="Excluded" items={plan.excluded} />
        </div>
      ) : expanded ? (
        <div className="context-selection-empty">No extra context selected.</div>
      ) : null}
    </section>
  );
}

/**
 * Renders or coordinates Context Selection Group for the Context selection transparency UI
 * flow.
 */
function ContextSelectionGroup({ title, items }: { title: string; items: ContextAssemblyItem[] }) {
  if (items.length === 0) return null;

  return (
    <div className="context-selection-group">
      <div className="context-selection-group-title">{title}</div>
      <div className="context-selection-items">
        {items.map((item) => (
          <div key={`${title}-${item.item_type}-${item.id}`} className="context-selection-item">
            <span>{item.title}</span>
            <small>{item.reason}</small>
          </div>
        ))}
      </div>
    </div>
  );
}

/** Disclose exactly which routing permission the selected profile offers. */
function routeLabel(route: string) {
  if (route === 'automatic') return 'Automatic · split when needed';
  if (route === 'direct') return 'Direct · no splitting';
  return route;
}

/** Disambiguate identical chapter titles and distinct fact and note permissions. */
function sourceLabel(item: { source?: SourceKey; story_name?: string | null; title: string }) {
  const kind = item.source?.kind;
  const qualifier =
    kind === 'world_fact'
      ? null
      : kind === 'timeline_event'
        ? 'Event'
        : kind === 'world_entry'
          ? 'Notes'
          : item.story_name || item.source?.story_id;
  return [qualifier, item.title].filter(Boolean).join(' · ');
}

/** Limit DOM work without dropping choices. Reopen on a moved owner after a scope change. */
function PagedSources({
  items,
  label,
  restore,
  children,
}: {
  items: Source[];
  label: string;
  restore?: string;
  children: (item: Source, index: number) => ReactNode;
}) {
  const [filter, setFilter] = useState('');
  const [page, setPage] = useState(() => {
    const position = restore
      ? items.findIndex((item) => item.source && sourceIdentity(item.source) === restore)
      : -1;
    return Math.max(0, Math.floor(position / 30));
  });
  const query = filter.trim().toLowerCase();
  const matches = query
    ? items.filter((item) => sourceLabel(item).toLowerCase().includes(query))
    : items;
  const last = Math.max(0, Math.ceil(matches.length / 30) - 1);
  const current = Math.min(page, last);
  return (
    <>
      {items.length > 30 && (
        <nav aria-label={label + ' pages'} className="scene-pages">
          <input
            type="search"
            aria-label={'Filter ' + label}
            placeholder={'Filter ' + label}
            value={filter}
            onChange={(e) => {
              setPage(0);
              setFilter(e.target.value);
            }}
          />
          <button
            type="button"
            className="btn-ghost"
            disabled={!current}
            onClick={() => setPage(current - 1)}
          >
            Previous
          </button>
          <span role="status">
            {matches.length ? current * 30 + 1 : 0}–{Math.min(matches.length, (current + 1) * 30)}{' '}
            of {matches.length}
          </span>
          <button
            type="button"
            className="btn-ghost"
            disabled={current === last}
            onClick={() => setPage(current + 1)}
          >
            Next
          </button>
        </nav>
      )}
      {matches
        .slice(current * 30, (current + 1) * 30)
        .map((item, i) => children(item, current * 30 + i))}
    </>
  );
}

/** Render author approval on top of the workspace without remounting its editor. */
export function AiOperationReview({
  session,
  onOpenCitation,
  viewpoints,
}: {
  session: AiOperationSession;
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  viewpoints?: Array<{ id: string; name: string }>;
}) {
  const [sceneDraft, setSceneDraft] = useState<{ id: string; policy: ScenePolicy } | null>(null);
  const review = useSyncExternalStore(session.subscribe, session.snapshot);
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [clock, setClock] = useState(0);
  const restoreControl = useRef<string | null>(null);
  const [restoreSource, setRestoreSource] = useState<{ id: string; identity: string } | null>(null);
  const visible = !!review;
  useEffect(() => {
    const element = dialog.current;
    if (!element || !visible) return;
    const previous = document.activeElement;
    if (typeof element.showModal === 'function') element.showModal();
    else element.setAttribute('open', '');
    element.querySelector<HTMLElement>('button')?.focus();
    return () => {
      element.close?.();
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, [visible]);
  useEffect(() => {
    if (!review?.preview) return;
    // Scope changes replace the local preview. Keep keyboard focus inside the dialog.
    const restore = restoreControl.current;
    restoreControl.current = null;
    const previous =
      restore && dialog.current
        ? Array.from(dialog.current.querySelectorAll<HTMLElement>('[data-source-control]')).find(
            (element) => element.dataset.sourceControl === restore,
          )
        : undefined;
    if (previous) previous.focus();
    else if (dialog.current && !dialog.current.contains(document.activeElement)) {
      dialog.current.querySelector('select')?.focus();
    }
    const refreshClock = () => setClock(window.performance.now());
    refreshClock();
    const timer = window.setTimeout(
      refreshClock,
      Math.max(0, Math.ceil(review.expiresAt - window.performance.now())),
    );
    return () => window.clearTimeout(timer);
  }, [review]);
  if (!review) return null;
  const { preview: prepared, scope, id } = review;
  const route = review.selectedRoute ?? prepared?.execution.route ?? '';
  const preview = prepared && { ...prepared, budget: firstRequestBudget(prepared, route) };
  const overBudget = preview?.budget.phase &&
    (preview.budget.shortfall > 0 || !preview.budget.output_tokens);
  const expired = !!preview && clock >= review.expiresAt;
  const routeAvailable = preview?.routes.includes(route);
  const draft = sceneDraft?.id === id ? sceneDraft.policy : null;
  const choices = [...(preview?.included ?? []), ...(preview?.omitted ?? [])].filter((item) => {
    const source = item.source;
    if (!source) return false;
    // Keep conflicting pins and exclusions removable. An excluded parent note would
    // otherwise silently keep its confirmed facts unavailable in this mode.
    if (scope.confirmed_only && source.kind !== 'world_fact') {
      return [scope.pinned_sources, scope.excluded_sources].some((list) =>
        list.some((key) => sourceIdentity(key) === sourceIdentity(source)),
      );
    }
    const isWorld = review.targetStoryId === 'world-entry';
    return !(
      source.document_id === review.targetId &&
      (isWorld
        ? source.kind === 'world_entry'
        : source.kind === 'manuscript' && source.story_id === review.targetStoryId)
    );
  });
  const cancel = () => {
    restoreControl.current = null;
    return session.cancel(id);
  };
  const changeScope = (mode: AiScope['mode']) =>
    session.refresh(id, {
      ...scope,
      mode,
      semantic: mode === 'active' ? false : scope.semantic,
      document_ids: [],
      source_keys: [],
    });
  // Narrow an existing preview without bringing any omitted records back into scope.
  // Parent notes are left unselected. Explicit exclusion would also suppress their facts.
  const sceneFacts = (preview?.included ?? []).flatMap(({ source }) =>
    source?.kind === 'world_fact' ? [source] : [],
  );
  const factsOnly =
    scope.mode === 'selected' &&
    !scope.document_ids.length &&
    scope.source_keys.every((key) => key.kind === 'world_fact');
  // A conflicting pin must stay visible until the author resolves it, never silently drop it.
  const toggleSource = (
    list: 'source_keys' | 'pinned_sources' | 'excluded_sources',
    source: SourceKey,
  ) => {
    restoreControl.current = list + sourceIdentity(source);
    const current = scope[list];
    const without = current.filter((key) => sourceIdentity(key) !== sourceIdentity(source));
    session.refresh(id, {
      ...scope,
      [list]: without.length === current.length ? [...current, source] : without,
    });
    // Refresh assigns a fresh operation identity before its asynchronous preview begins.
    const renewed = session.snapshot();
    if (renewed) setRestoreSource({ id: renewed.id, identity: sourceIdentity(source) });
  };
  return (
    <dialog
      ref={dialog}
      className="modal model-profile-modal ai-operation-review"
      aria-labelledby="ai-review-heading"
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          event.stopPropagation();
          cancel();
        }
      }}
      onCancel={(event) => {
        event.preventDefault();
        cancel();
      }}
    >
      <header className="modal-head">
        <div>
          <h2 id="ai-review-heading">Review AI request</h2>
          <span className="sub">No content sent yet</span>
        </div>
        <button type="button" className="modal-x" aria-label="Cancel preview" onClick={cancel}>
          ×
        </button>
      </header>
      <div className="modal-body">
        {review.error && <p role="alert">{review.error}</p>}
        {!review.error && !preview && <p role="status">Preparing local preview…</p>}
        {preview && (
          <>
            <section className="model-profile-form-section">
              <h3>{preview.model}</h3>
              <p>{preview.destination}</p>
              {preview.continuation && (
                <p>
                  Continue from cursor · up to {preview.continuation.max_words} words.
                  {preview.continuation.include_following
                    ? ' Following text may appear in the reviewed excerpt.'
                    : ' Following prose is excluded from the cursor excerpt.'}
                </p>
              )}
              {review.direction && (
                <>
                  <h4>Writing directions</h4>
                  <pre style={{ whiteSpace: 'pre-wrap' }}>{review.direction}</pre>
                </>
              )}
              {preview.creative && (
                <>
                  <h4>Assistant intent</h4>
                  <p>
                    {preview.creative.action} · {preview.creative.focus}
                  </p>
                  {preview.creative.reuse && (
                    <>
                      <h4>Reusing {preview.creative.reuse.label}</h4>
                      <pre style={{ whiteSpace: 'pre-wrap' }}>{preview.creative.reuse.text}</pre>
                    </>
                  )}
                </>
              )}
              {preview.history &&
                (preview.history.length ? (
                  <details>
                    <summary>Conversation history · {preview.history.length} turns</summary>
                    {preview.budget.omitted_history == null ? (
                      <p>Older turns may be trimmed to fit the model’s context limit.</p>
                    ) : (
                      <p>Oldest turns omitted from the first request · {preview.budget.omitted_history}</p>
                    )}
                    {preview.history.map((turn, index) => (
                      <pre key={index}>
                        {turn.role}: {turn.text}
                      </pre>
                    ))}
                  </details>
                ) : (
                  <p>Conversation history excluded.</p>
                ))}
              {preview.writing_guidance && (
                <>
                  <h4>Included writing guidance</h4>
                  <pre style={{ whiteSpace: 'pre-wrap' }}>{preview.writing_guidance.text}</pre>
                </>
              )}
              <p>Context limit {preview.context_limit} tokens</p>
              {preview.budget.phase && (
                <>
                  <h4>
                    First request · {phaseLabels[preview.budget.phase]}
                  </h4>
                  {preview.budget.phase === 'continuity_section' && !!preview.budget.section_count && (
                    <p>Section 1 of {preview.budget.section_count} planned for this audit.</p>
                  )}
                  {preview.budget.target && (
                    <p style={{ overflowWrap: 'anywhere' }}>
                      Target · {preview.budget.target.title} · {preview.budget.target.story_id}/
                      {preview.budget.target.document_id}
                    </p>
                  )}
                  <p>
                    The estimate counts one token per UTF-8 byte plus message framing. It includes
                    the system instructions ({preview.budget.instruction_tokens} tokens).
                    Later requests are checked separately. The total for all sections, follow-ups
                    and retries is unknown.
                  </p>
                </>
              )}
              <p>
                {Object.entries(preview.settings)
                  .map(
                    ([name, value]) =>
                      // Native sampling settings are f32 values, expanded to doubles over IPC.
                      name.replace(/_/g, ' ') + ' ' +
                      (typeof value === 'number' && !Number.isInteger(value)
                        ? Number(value.toPrecision(7))
                        : String(value ?? 'unavailable')),
                  )
                  .join(' · ')}
              </p>
              <p>
                {preview.budget.estimated ? 'Estimated' : 'Measured'} input{' '}
                {preview.budget.input_tokens} · Output {preview.budget.output_tokens} · Margin{' '}
                {preview.budget.margin}
              </p>
              {preview.budget.phase && (
                <p>
                  Minimum reply {preview.budget.minimum_output} · Requested limit{' '}
                  {preview.budget.preferred_output}
                </p>
              )}
              {preview.budget.shortfall > 0 && (
                <p role="alert">
                  Short by {preview.budget.shortfall} tokens.
                  {' '}Narrow the scope or choose a larger window.
                </p>
              )}
            </section>
            {!review.askSelection && (
              <label className="field">
                <span>Allowed context</span>
                <select
                  aria-label="Allowed context"
                  disabled={!!draft}
                  value={scope.mode}
                  onChange={(event) => changeScope(event.target.value as AiScope['mode'])}
                >
                  <option value="active">Current document only</option>
                  {review.targetStoryId !== 'world-entry' && (
                    <option value="story">Current story</option>
                  )}
                  <option value="selected">Current and selected documents</option>
                  <option value="project">Entire project</option>
                </select>
              </label>
            )}
            {scope.mode !== 'active' && (
              <label className="checkbox-row">
                <input
                  type="checkbox"
                  disabled={!!draft}
                  checked={scope.semantic ?? false}
                  onChange={(event) =>
                    session.refresh(id, { ...scope, semantic: event.target.checked })
                  }
                />
                Include matches by meaning from allowed sources (local search)
              </label>
            )}
            {!review.askSelection && review.scene && (
              <div className="scene-policy-notice">
                <p>
                  {review.scene.label}
                  {review.scene.mixed
                    ? ' · This chapter has different or unknown dates or viewpoints. One cutoff affects the whole request.'
                    : ''}
                  {!review.scene.policy
                    ? ' No verified cutoff is available. Save and check the scene details.'
                    : ' Check the year and viewpoint before sending.'}
                </p>
                {review.scene.policy && (
                  <button
                    type="button"
                    className="btn-ghost"
                    disabled={!!draft}
                    onClick={() =>
                      session.refresh(id, { ...scope, temporal: review.scene!.policy! })
                    }
                  >
                    Use {review.scene.label} ·{' '}
                    {orderedYear(review.scene.policy.cutoff, review.scene.policy.cutoff_order)}
                  </button>
                )}
              </div>
            )}
            {!review.askSelection && (
              <ScenePolicyFields
                value={draft ?? scope.temporal}
                viewpoints={viewpoints}
                dirty={!!draft}
                onChange={(policy) => setSceneDraft({ id, policy })}
                onApply={() => {
                  if (draft) session.refresh(id, { ...scope, temporal: draft });
                }}
              />
            )}
            {review.askSelection && preview.selection && (
              <section className="model-profile-form-section">
                <h3>Ask about this passage</h3>
                <p>Question</p>
                <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                  {review.askSelection.question}
                </pre>
                <p>Selected text</p>
                <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                  {preview.selection.selected}
                </pre>
                <label className="field">
                  Passage context
                  <select
                    value={review.askSelection.scope}
                    onChange={(event) =>
                      session.refreshAskSelection(
                        id,
                        event.target.value as 'selection' | 'scene' | 'chapter',
                      )
                    }
                  >
                    <option value="selection">Selection only</option>
                    {review.targetStoryId !== 'world-entry' && (
                      <option value="scene">Selected scene</option>
                    )}
                    <option value="chapter">
                      {review.targetStoryId === 'world-entry' ? 'Entire entry' : 'Whole chapter'}
                    </option>
                  </select>
                </label>
                {review.askSelection.scope !== 'selection' && !preview.selection.needs_choice && (
                  <>
                    <p>Approved excerpt if sent</p>
                    <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                      {preview.selection.excerpt}
                    </pre>
                  </>
                )}
                <p>Advice only. Other documents and earlier messages are excluded.</p>
              </section>
            )}
            {!review.askSelection && preview.selection && (
              <section className="model-profile-form-section">
                <h3>
                  {preview.continuation
                    ? 'Cursor and surrounding text'
                    : 'Selection and surrounding text'}
                </h3>
                {!preview.continuation && scope.strict_scene && scope.temporal.mode === 'scene' && (
                  <p>
                    The cutoff checks supporting sources. Even the current scene can reveal later
                    events. Selection only leaves out surrounding prose.
                  </p>
                )}
                <label className="field">
                  Surrounding text
                  <select
                    value={scope.selection_context ?? 'scene'}
                    disabled={!!draft}
                    onChange={(event) =>
                      session.refresh(id, {
                        ...scope,
                        selection_context: event.target.value as AiScope['selection_context'],
                      })
                    }
                  >
                    <option value="scene">Within the selected scene</option>
                    <option value="selection">
                      {preview.continuation ? 'Cursor only' : 'Selection only'}
                    </option>
                    <option value="nearby">Nearby text across scene breaks</option>
                  </select>
                </label>
                {!preview.continuation && <p>Selected text</p>}
                <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                  {preview.selection.selected}
                </pre>
                <p>
                  Surrounding excerpt · {preview.selection.before_bytes} bytes before ·{' '}
                  {preview.selection.after_bytes} bytes after
                </p>
                <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                  {preview.selection.excerpt}
                </pre>
              </section>
            )}
            {scope.temporal.mode === 'scene' && (
              <div className="scene-policy-notice">
                <label className="checkbox-row">
                  <input
                    type="checkbox"
                    checked={!!scope.strict_scene}
                    disabled={!!draft || !!scope.confirmed_only}
                    onChange={(event) =>
                      session.refresh(id, {
                        ...scope,
                        strict_scene: event.target.checked,
                        allow_full_target: false,
                      })
                    }
                  />
                  Strict scene filtering
                </label>
                {review.targetStoryId !== 'world-entry' && !review.askSelection && (
                  <label className="checkbox-row">
                    <input
                      type="checkbox"
                      checked={!!scope.confirmed_only}
                      disabled={!!draft}
                      onChange={(event) =>
                        session.refresh(id, {
                          ...scope,
                          strict_scene: true,
                          confirmed_only: event.target.checked,
                        })
                      }
                    />
                    Confirmed viewpoint knowledge only
                  </label>
                )}
                {scope.confirmed_only && (
                  <>
                    <p>
                      Only eligible facts this viewpoint learned by the cutoff can support the
                      current text. Notes, other chapters, timeline events and chat history stay
                      out. Fact pins include only confirmed facts. Remove conflicting pins, writing
                      guides or reused output before sending.
                    </p>
                    {scope.writing_guides && (
                      <button
                        type="button"
                        className="btn-ghost"
                        disabled={!!draft}
                        onClick={() => session.refresh(id, { ...scope, writing_guides: undefined })}
                      >
                        Remove writing guides for this request
                      </button>
                    )}
                    <p>
                      Review your current text and instructions for spoilers. This filter cannot
                      remove details you supply or guarantee what the model will infer.
                    </p>
                    {(scope.mode === 'active' || scope.mode === 'story') && (
                      <p>
                        Choose selected documents or the entire project to allow supporting facts.
                      </p>
                    )}
                    {draft?.mode === 'research' && (
                      <p role="alert">Applying research mode turns off confirmed knowledge only.</p>
                    )}
                  </>
                )}
                {!scope.confirmed_only && (
                  <p>
                    {scope.strict_scene
                      ? 'Supporting notes and unsaved prose are withheld. Supporting passages need a verified date by the cutoff and the chosen viewpoint.'
                      : 'Supporting chapters and notes can include undated or future events.'}
                  </p>
                )}
                {preview.active_text != null && (
                  <details>
                    <summary>Review full current document</summary>
                    <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                      {preview.active_text}
                    </pre>
                  </details>
                )}
                {preview.target_warning && (
                  <>
                    <p>{preview.target_warning}.</p>
                    <label className="checkbox-row">
                      <input
                        type="checkbox"
                        checked={!!scope.allow_full_target}
                        disabled={!!draft}
                        onChange={(event) =>
                          session.refresh(id, { ...scope, allow_full_target: event.target.checked })
                        }
                      />
                      Allow the full current document for this request
                    </label>
                  </>
                )}
              </div>
            )}
            {scope.temporal.mode === 'scene' &&
              !scope.confirmed_only &&
              review.targetStoryId !== 'world-entry' && (
                <div className="scene-policy-notice">
                  <p>
                    Scene dates and recorded knowledge filter structured facts. Prose and notes can
                    reveal later events or details the viewpoint character has yet to learn.
                  </p>
                  {scope.mode !== 'active' && !factsOnly && sceneFacts.length > 0 && (
                    <button
                      type="button"
                      className="btn-ghost"
                      disabled={!!draft}
                      onClick={() =>
                        session.refresh(id, {
                          ...scope,
                          mode: 'selected',
                          document_ids: [],
                          source_keys: sceneFacts,
                        })
                      }
                    >
                      Keep current chapter and included facts only
                    </button>
                  )}
                </div>
              )}
            {scope.mode !== 'active' && choices.length > 0 && (
              <fieldset className="story-memory-sources" disabled={!!draft}>
                <legend>Additional sources</legend>
                <PagedSources
                  key={scope.revision}
                  items={choices}
                  label="additional sources"
                  restore={restoreSource?.id === id ? restoreSource.identity : undefined}
                >
                  {(item) => {
                    const source = item.source!;
                    const identity = sourceIdentity(source);
                    const label = sourceLabel(item);
                    return (
                      <div key={identity} className="story-memory-source">
                        <span>{label}</span>
                        {(['source_keys', 'pinned_sources', 'excluded_sources'] as const).map(
                          (list) => {
                            if (
                              scope.confirmed_only &&
                              source.kind !== 'world_fact' &&
                              (list === 'source_keys' ||
                                !scope[list].some((key) => sourceIdentity(key) === identity))
                            )
                              return null;
                            if (list === 'source_keys' && scope.mode !== 'selected') return null;
                            const action =
                              list === 'source_keys'
                                ? 'Include'
                                : list === 'pinned_sources'
                                  ? 'Pin'
                                  : 'Exclude';
                            return (
                              <label key={list}>
                                <input
                                  type="checkbox"
                                  data-source-control={list + identity}
                                  aria-label={action + ' ' + label}
                                  checked={scope[list].some(
                                    (key) => sourceIdentity(key) === identity,
                                  )}
                                  onChange={() => toggleSource(list, source)}
                                />
                                {action}
                              </label>
                            );
                          },
                        )}
                      </div>
                    );
                  }}
                </PagedSources>
              </fieldset>
            )}
            {!review.askSelection && !scope.confirmed_only && scope.mode !== 'active' &&
              !preview.continuation && preview.creative?.action !== 'ask' &&
              preview.creative?.action !== 'explore' && (
              <section className="model-profile-form-section">
                <label className="checkbox-row">
                  <input
                    type="checkbox"
                    checked={!!scope.allow_followups}
                    disabled={!!draft}
                    onChange={(event) =>
                      session.refresh(id, { ...scope, allow_followups: event.target.checked })
                    }
                  />
                  Allow full-document follow-ups
                </label>
                {scope.allow_followups ? (
                  <>
                    <p>
                      The model can see this list and request any listed document in full,
                      including unsaved edits, without another approval.
                    </p>
                    <h4>Follow-up catalog · {preview.catalog?.length ?? 0}</h4>
                    {preview.catalog?.length ? (
                      <ul style={{ overflowWrap: 'anywhere' }}>
                        {preview.catalog.map((doc) => (
                          <li key={JSON.stringify([doc.story_id, doc.document_id])}>
                            {doc.title} · {doc.story_id}/{doc.document_id} · {doc.document_type} ·{' '}
                            {doc.status} · {doc.kind || 'No kind'} · {doc.pinned ? 'Pinned' : 'Unpinned'}
                          </li>
                        ))}
                      </ul>
                    ) : (
                      <p>No additional full documents are available.</p>
                    )}
                    {!!preview.catalog_omitted && (
                      <p>
                        {preview.catalog_omitted} more outside the catalog limit. Narrow the scope
                        to review a different list.
                      </p>
                    )}
                  </>
                ) : (
                  <p>
                    Excerpts only for supporting sources, except full pins. No additional
                    document titles or bodies can be requested.
                  </p>
                )}
              </section>
            )}
            <SourceEvidence
              evidence={preview.evidence?.map((item, index) =>
                preview.budget.omitted_evidence?.includes(index)
                  ? { ...item, reason: 'Omitted from the first request for space. ' + item.reason }
                  : item,
              )}
              heading="Planned excerpts"
              action="Cancel preview and open source"
              onOpenCitation={
                onOpenCitation
                  ? (anchor) => {
                      void cancel();
                      onOpenCitation(anchor);
                    }
                  : undefined
              }
            />
            {!review.askSelection && !scope.confirmed_only && (
              <p>
                Excluding a note also excludes its facts.
                Include required pins or unpin them before sending.
              </p>
            )}
            {!preview.history && (
              <p>
                {scope.mode === 'project' &&
                !scope.excluded_sources.length &&
                scope.temporal.mode === 'research'
                  ? 'Chat history may be included.'
                  : 'Prior chat messages are excluded in this scope.'}
              </p>
            )}
            {(['included', 'omitted'] as const).map((group) => (
              <section key={group} className="context-selection-group">
                <h3>{group === 'included' ? 'Included' : 'Excluded'}</h3>
                {preview[group].length === 0 ? (
                  'None'
                ) : (
                  <PagedSources
                    key={scope.revision}
                    items={preview[group]}
                    label={group === 'included' ? 'included sources' : 'excluded sources'}
                  >
                    {(item, index) => (
                      <div key={group + index} className="context-selection-item">
                        <span>{sourceLabel(item)}</span>
                        <small>
                          {[item.status, item.pinned ? 'required pin' : null, item.reason]
                            .filter(Boolean)
                            .join(' · ')}
                        </small>
                      </div>
                    )}
                  </PagedSources>
                )}
              </section>
            ))}
            {preview.blockers.map((blocker, index) => (
              <p key={index} role="alert">
                {blocker}
              </p>
            ))}
            {preview.routes.length > 1 || !routeAvailable ? (
              <label className="field">
                <span>Processing route</span>
                <select
                  aria-label="Processing route"
                  value={routeAvailable ? route : ''}
                  onChange={(event) => session.chooseRoute(id, event.target.value)}
                >
                  {!routeAvailable && (
                    <option value="" disabled>
                      Choose an available route
                    </option>
                  )}
                  {preview.routes.map((value) => (
                    <option key={value} value={value}>
                      {routeLabel(value)}
                    </option>
                  ))}
                </select>
              </label>
            ) : (
              <p>Route · {routeLabel(route)}</p>
            )}
            {preview.budget.shortfall > 0 && preview.routes.includes('automatic') && (
              <p>Automatic processing allows sections if the required context fits each call.</p>
            )}
            {expired && <p role="alert">Preview expired. Refresh to review again.</p>}
          </>
        )}
        <CaptureControls projectPath={review.projectPath} />
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn-ghost" onClick={cancel}>
          Cancel
        </button>
        {(expired || review.error) && (
          <button
            type="button"
            className="btn-primary"
            onClick={() => session.refresh(id, scope)}
            disabled={!!draft}
          >
            Refresh preview
          </button>
        )}
        {!expired && !review.error && (
          <button
            type="button"
            className="btn-primary"
            disabled={!preview || !!preview.blockers.length || !routeAvailable || !!draft || !!overBudget}
            onClick={() => {
              if (preview) void session.approve(id, route);
            }}
          >
            Approve and send
          </button>
        )}
      </footer>
    </dialog>
  );
}

/** Keep consent, storage location, expiry and purge together on the local preview. */
function CaptureControls({ projectPath }: { projectPath: string }) {
  const [status, setStatus] = useState<CaptureStatus | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let disposed = false;
    void manageCapture(projectPath, 'status')
      .then((result) => {
        if (!disposed) setStatus(result);
      })
      .catch(() => {
        if (!disposed) setError('Cannot read capture status.');
      });
    return () => {
      disposed = true;
    };
  }, [projectPath]);
  const update = async (action: 'enable' | 'purge') => {
    setBusy(true);
    setError('');
    try {
      setStatus(await manageCapture(projectPath, action));
    } catch {
      setError(
        action === 'purge'
          ? 'Purge failed. Some captures may remain.'
          : 'Capture could not be enabled.',
      );
    } finally {
      setBusy(false);
    }
  };
  return (
    <details className="model-profile-warning-details">
      <summary>Local diagnostics{status?.enabled ? ' · raw capture on' : ''}</summary>
      {error && <p role="alert">{error}</p>}
      {status && (
        <>
          <p>Local folder · {status.location}</p>
          <p>
            Capture workflow and status only for this project. Manuscript text, prompts and keys
            stay excluded. Raw diagnostics expire after five minutes.
          </p>
          {status.enabled && status.expires_at && (
            <p>Expires {new Date(status.expires_at * 1000).toLocaleTimeString()}</p>
          )}
          {!status.enabled && (
            <button
              type="button"
              className="btn-ghost"
              disabled={busy}
              onClick={() => void update('enable')}
            >
              Enable raw capture for 5 minutes
            </button>
          )}
          <button
            type="button"
            className="btn-ghost"
            disabled={busy}
            onClick={() => void update('purge')}
          >
            Purge captures
          </button>
        </>
      )}
    </details>
  );
}
