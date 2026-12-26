/**
 * Renders the Context selection transparency interface for the ai feature. Components here
 * translate props and store state into author-facing controls.
 */
import { type ComponentRef, useEffect, useRef, useState, useSyncExternalStore } from 'react';
import {
  manageCapture,
  type AiOperationSession,
  type AiScope,
  type CaptureStatus,
} from './ai-operation';

import {
  contextPlanHasSelectableContext,
  contextPlanSummary,
} from './context-selection-transparency.store';
import type {
  ContextAssemblyItem,
  ContextAssemblyPlan,
} from './context-assembly-from-worldbuilding.types';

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

/** Render author approval on top of the workspace without remounting its editor. */
export function AiOperationReview({ session }: { session: AiOperationSession }) {
  const review = useSyncExternalStore(session.subscribe, session.snapshot);
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [clock, setClock] = useState(0);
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
    if (dialog.current && !dialog.current.contains(document.activeElement)) {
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
  const { preview, scope, id } = review;
  const expired = !!preview && clock >= review.expiresAt;
  const route = review.selectedRoute ?? preview?.execution.route ?? '';
  const routeAvailable = preview?.routes.includes(route);
  const choices = [...(preview?.included ?? []), ...(preview?.omitted ?? [])].filter(
    (item) => item.document_id !== review.targetId,
  );
  const cancel = () => session.cancel(id);
  const changeScope = (mode: AiScope['mode'], document_ids: string[] = []) =>
    session.refresh(id, { ...scope, mode, document_ids });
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
              <p>Context limit {preview.context_limit} tokens</p>
              <p>
                {Object.entries(preview.settings)
                  .map(
                    ([name, value]) =>
                      name.replace(/_/g, ' ') + ' ' + String(value ?? 'unavailable'),
                  )
                  .join(' · ')}
              </p>
              <p>
                {preview.budget.estimated ? 'Estimated' : 'Measured'} input{' '}
                {preview.budget.input_tokens} · Output {preview.budget.output_tokens} · Margin{' '}
                {preview.budget.margin}
              </p>
              {preview.budget.shortfall > 0 && (
                <p role="alert">
                  Short by {preview.budget.shortfall} tokens. Narrow the scope or choose a larger
                  window.
                </p>
              )}
            </section>
            <label className="field">
              <span>Allowed context</span>
              <select
                aria-label="Allowed context"
                value={scope.mode}
                onChange={(event) => changeScope(event.target.value as AiScope['mode'])}
              >
                <option value="active">Current document only</option>
                <option value="selected">Current and selected documents</option>
                <option value="project">Entire project</option>
              </select>
            </label>
            {scope.mode === 'selected' && (
              <fieldset>
                <legend>Additional sources</legend>
                {choices.map((item) => (
                  <label key={item.document_id}>
                    <input
                      type="checkbox"
                      checked={scope.document_ids.includes(item.document_id)}
                      onChange={(event) =>
                        changeScope(
                          'selected',
                          event.target.checked
                            ? [...scope.document_ids, item.document_id]
                            : scope.document_ids.filter((value) => value !== item.document_id),
                        )
                      }
                    />
                    {item.title}
                  </label>
                ))}
              </fieldset>
            )}
            <p>
              Follow-up retrieval stays within this scope. Include required pins or unpin them
              before sending.
            </p>
            <p>
              {scope.mode === 'project'
                ? 'Chat history may be included.'
                : 'Prior chat messages are excluded in this scope.'}
            </p>
            {(['included', 'omitted'] as const).map((group) => (
              <section key={group} className="context-selection-group">
                <h3>{group === 'included' ? 'Included' : 'Excluded'}</h3>
                {preview[group].length === 0
                  ? 'None'
                  : preview[group].map((item, index) => (
                      <div key={group + index} className="context-selection-item">
                        <span>{item.title}</span>
                        <small>{item.reason}</small>
                      </div>
                    ))}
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
          <button type="button" className="btn-primary" onClick={() => session.refresh(id, scope)}>
            Refresh preview
          </button>
        )}
        {!expired && !review.error && (
          <button
            type="button"
            className="btn-primary"
            disabled={!preview || !!preview.blockers.length || !routeAvailable}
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
