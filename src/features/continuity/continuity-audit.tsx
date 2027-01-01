/**
 * Renders the Continuity audit interface for the continuity feature. Components here translate
 * props and store state into author-facing controls.
 */
import type {
  AssistantActiveDocumentInput,
  AssistantRetrievalStep,
} from '../ai/assistant-chat.types';
import { useState } from 'react';
import type { EvidenceAnchor } from '../search/story-memory.types';
import { SourceEvidence } from '../search/source-evidence';
import type { ReviewImports } from '../review/queue-types';
import { QueueImport } from '../review/queue-import';
import { continuityCandidate } from '../review/queue-source';
import { hasContinuityProof, manuscriptLocations, supportingAccounts } from './continuity-proof';
import {
  activeContinuityIssues,
  continuityAuditCanRun,
  continuityAuditIssueCounts,
  continuityAuditIssueSeverityClass,
  continuityAuditIssueSeverityLabel,
  requestedContinuityDocumentCount,
} from './continuity-audit.store';
import type {
  AuditCitation,
  ContinuityAuditResponse,
  ContinuityIssue,
} from './continuity-audit.types';

/**
 * Describes the Continuity Audit View Props shape used by the Continuity audit workflow.
 */
interface ContinuityAuditViewProps {
  review?: ReviewImports;
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  staleIssueIds?: string[];
  activeDocument: AssistantActiveDocumentInput | null;
  result?: ContinuityAuditResponse | null;
  loading?: boolean;
  error?: string | null;
  /** The shell derives readiness from the same selected profile used by the Assistant. */
  modelLabel?: string;
  readinessMessage?: string;
  onCheckModel?: () => void;
  onRun: () => void;
  onStageIssueEdit?: (issue: ContinuityIssue) => void;
  onStageAllIssueEdits?: (issues: ContinuityIssue[]) => void;
  selectedIssueId?: string | null;
  onSelectIssue?: (issueId: string, passageStart?: number) => void;
  onUpdateIssueState?: (
    issue: ContinuityIssue,
    status: 'open' | 'resolved' | 'ignored' | 'planned_revision',
  ) => void;
}

/**
 * Renders or coordinates Continuity Audit View for the Continuity audit UI flow.
 */
export function ContinuityAuditView({
  review,
  activeDocument,
  result = null,
  loading = false,
  error = null,
  modelLabel,
  readinessMessage,
  onCheckModel,
  onRun,
  onStageIssueEdit,
  onStageAllIssueEdits,
  selectedIssueId = null,
  onOpenCitation,
  staleIssueIds = [],
  onSelectIssue,
  onUpdateIssueState,
}: ContinuityAuditViewProps) {
  const unavailable = result?.parsed_response.status === 'not_run';
  const missing = result?.coverage?.missing ?? [];
  const gaps = Object.entries(result?.coverage?.gaps ?? {});
  const unresolved = result?.coverage?.unresolved_decisions ?? [];
  const partial =
    gaps.length > 0 || missing.length > 0 || result?.parsed_response.status === 'partial';
  const allIssues = unavailable ? [] : (result?.issues ?? []);
  const issues = activeContinuityIssues(allIssues);
  const plans = allIssues.filter((issue) => issue.status === 'planned_revision');
  const hiddenIssueCount = allIssues.length - issues.length;
  const counts = continuityAuditIssueCounts(allIssues);
  // A decision belongs to this exact result object. A rerun may reuse the finding ID.
  const [choices, setChoices] = useState(new Map<ContinuityIssue, string>());
  const permitted = (issue: ContinuityIssue) =>
    issue.claim_kind !== 'internal_contradiction' ||
    supportingAccounts(issue).includes(Number(choices.get(issue)));
  const diffSuggestions = issues.filter(
    (issue) =>
      !!issue.suggested_edit &&
      permitted(issue) &&
      actionable(issue, staleIssueIds.includes(issue.id)),
  );
  const canRun = continuityAuditCanRun(activeDocument) && !loading && !readinessMessage;
  const requestedSourceCount = requestedContinuityDocumentCount(result);
  const summaryText = result ? auditSummaryText(result) : null;

  return (
    <aside className="sidebar mode-aside continuity-audit-panel" aria-label="Continuity panel">
      <div className="ctx-head">
        <div>
          <h3>Continuity</h3>
          <div className="ctx-sub">{activeDocument?.title ?? 'No manuscript open'}</div>
        </div>
      </div>
      <div className="ctx-body">
        <div className="ctx-section continuity-audit-actions">
          {modelLabel && (
            <p className="audit-empty" style={{ overflowWrap: 'anywhere' }}>
              Model · {modelLabel}
            </p>
          )}
          {readinessMessage && (
            <div className="audit-note">
              <span role="status">{readinessMessage}</span>
              {onCheckModel && (
                <button type="button" className="chip" onClick={onCheckModel}>
                  Check model profile
                </button>
              )}
            </div>
          )}
          <button
            type="button"
            className={loading ? 'btn-primary audit-progress-button' : 'btn-primary'}
            disabled={!canRun}
            onClick={onRun}
            aria-live={loading ? 'polite' : undefined}
          >
            {loading ? (
              <>
                <span aria-hidden="true" />
                <small>Audit in progress</small>
              </>
            ) : (
              'Run audit'
            )}
          </button>
          <button
            type="button"
            className="audit-diff-toggle audit-preview-all"
            disabled={loading || diffSuggestions.length === 0 || !onStageAllIssueEdits}
            onClick={() => onStageAllIssueEdits?.(diffSuggestions)}
          >
            Preview all diffs
          </button>
          {!activeDocument && (
            <p className="audit-empty">Open a manuscript document to audit continuity.</p>
          )}
          {activeDocument?.story_id === 'world-entry' && (
            <p className="audit-empty">Continuity audit runs against manuscript documents.</p>
          )}
        </div>

        {error && <div className="world-entry-error">{error}</div>}
        {result && !unavailable && (loading || error) && (
          <p role="status">Showing findings from the previous audit.</p>
        )}
        {!loading &&
          !result &&
          !error &&
          activeDocument &&
          activeDocument.story_id !== 'world-entry' && (
            <p className="audit-empty continuity-empty">No audit has run for this document.</p>
          )}

        {result && (
          <>
            {unavailable && (
              <p className="audit-note" role="status">
                Audit did not run. {summaryText}
              </p>
            )}
            {partial && (
              <p className="audit-note" role="status">
                Incomplete audit. {result.coverage?.completed.length ?? 0} sections reviewed.
                {missing.length > 0 && ' Missing ' + missing.join(', ') + '.'}
              </p>
            )}
            {gaps.map(([name, reason]) => (
              <p key={name} className="audit-note">
                {name} · {reason}
              </p>
            ))}
            {unresolved.length > 0 && (
              <details className="audit-note">
                <summary>{unresolved.length} earlier review decisions need identification</summary>
                <p>
                  These decisions could not be assigned to one source. No findings were hidden by
                  them.
                </p>
                {unresolved.map((state, index) => (
                  <p key={index}>
                    {state.document_id} · {state.status} · {state.note ?? state.updated_at}
                  </p>
                ))}
              </details>
            )}
            {!unavailable && (
              <>
                <p className="audit-note">
                  Audit ratings reflect the model’s interpretation. You decide whether the passages
                  conflict and what to revise.
                </p>
                <div className="audit-summary" aria-label="Continuity audit summary">
                  <AuditStat className="sev-high" value={counts.high} label="High" />
                  <AuditStat className="sev-warning" value={counts.warning} label="Warnings" />
                  <AuditStat className="sev-info" value={counts.info} label="Info" />
                </div>
              </>
            )}
            <AuditRouteTrace result={result} />
            <AuditRetrievalTrace steps={result.retrieval_steps} />
            {hiddenIssueCount > 0 && (
              <div className="audit-note audit-state-note">
                <strong>{hiddenIssueCount} hidden</strong>
                <span>Resolved, ignored, or planned findings are hidden from active warnings.</span>
              </div>
            )}
            {review && plans.length > 0 && (
              <details className="audit-note">
                <summary>Planned revisions in this audit · {plans.length}</summary>
                <p>
                  A plan saves the model’s interpretation for review. You can also find earlier
                  plans in the review queue.
                </p>
                {plans.map((issue) => {
                  const candidate = continuityCandidate(issue);
                  return (
                    <div key={issue.id}>
                      <strong>Model interpretation</strong>
                      <p>{issue.message}</p>
                      {!loading && candidate && !staleIssueIds.includes(issue.id) ? (
                        <QueueImport review={review} candidate={candidate} />
                      ) : (
                        <p>Check this finding in a fresh audit before attaching a passage.</p>
                      )}
                    </div>
                  );
                })}
              </details>
            )}
            {issues.length > 0 && (
              <div className="audit-section-head audit-findings-head">
                <span>Findings</span>
                <span>
                  {issues.length} to review
                </span>
              </div>
            )}
            <div className="audit-list" aria-label="Continuity issues">
              {/* A provider's summary can repeat a claim the source checks downgraded.
                  Do not bring it back when the author plans or dismisses the last result. */}
              {issues.length === 0
                ? allIssues.length === 0 &&
                  !partial &&
                  !unavailable && (
                    <AuditEmptyResult
                      summary={summaryText}
                      requestedSourceCount={requestedSourceCount}
                    />
                  )
                : issues.map((issue) => (
                    <ContinuityIssueCard
                      key={issue.id}
                      review={loading ? undefined : review}
                      issue={issue}
                      choice={choices.get(issue) ?? ''}
                      choose={(value) =>
                        setChoices((previous) =>
                          new Map([...previous].filter(([key]) => allIssues.includes(key))).set(
                            issue,
                            value,
                          ),
                        )
                      }
                      permitted={permitted(issue)}
                      onOpenCitation={onOpenCitation}
                      stale={staleIssueIds.includes(issue.id)}
                      citations={result.coverage?.evidence[issue.id]}
                      onStageIssueEdit={onStageIssueEdit}
                      selected={issue.id === selectedIssueId}
                      onSelectIssue={onSelectIssue}
                      onUpdateIssueState={onUpdateIssueState}
                    />
                  ))}
            </div>
          </>
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Audit Empty Result for the Continuity audit UI flow.
 */
function AuditEmptyResult({
  summary,
  requestedSourceCount,
}: {
  summary: string | null;
  requestedSourceCount: number;
}) {
  if (summary) {
    return (
      <div className="audit-note">
        <strong>{requestedSourceCount > 0 ? 'Audit completed' : 'Audit response'}</strong>
        <span>Model summary</span>
        <span>{summary}</span>
      </div>
    );
  }

  return (
    <p className="audit-empty">
      {requestedSourceCount > 0
        ? 'Requested source documents were checked and no continuity issues were returned.'
        : 'No continuity issues found.'}
    </p>
  );
}

/**
 * Renders or coordinates Audit Stat for the Continuity audit UI flow.
 */
function AuditStat({
  className,
  value,
  label,
}: {
  className: string;
  value: number;
  label: string;
}) {
  return (
    <div className={`aud-stat ${className}`}>
      <span className="aud-num">{value}</span>
      <span className="aud-lbl">{label}</span>
    </div>
  );
}

/** Legacy and unsupported findings are still useful to read, but never authorize a write. */
function actionable(issue: ContinuityIssue, stale: boolean) {
  return !stale && hasContinuityProof(issue);
}

/**
 * Renders or coordinates Continuity Issue Card for the Continuity audit UI flow.
 */
function ContinuityIssueCard({
  review,
  choice,
  choose,
  permitted,
  issue,
  stale,
  onOpenCitation,
  citations,
  onStageIssueEdit,
  selected = false,
  onSelectIssue,
  onUpdateIssueState,
}: {
  review?: ReviewImports;
  choice: string;
  choose: (value: string) => void;
  permitted: boolean;
  issue: ContinuityIssue;
  stale: boolean;
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  citations?: AuditCitation[];
  onStageIssueEdit?: (issue: ContinuityIssue) => void;
  selected?: boolean;
  onSelectIssue?: (issueId: string, passageStart?: number) => void;
  onUpdateIssueState?: (
    issue: ContinuityIssue,
    status: 'open' | 'resolved' | 'ignored' | 'planned_revision',
  ) => void;
}) {
  const blocked = !actionable(issue, stale);
  const candidate = !blocked && review ? continuityCandidate(issue) : null;
  const accounts =
    issue.claim_kind === 'internal_contradiction' && !blocked ? supportingAccounts(issue) : [];
  const locations = blocked && !stale ? manuscriptLocations(issue) : [];
  const legacyRanges = !issue.verification && !issue.evidence && !!citations?.length;
  const severityClass = continuityAuditIssueSeverityClass(issue.severity);
  const severityLabel = continuityAuditIssueSeverityLabel(issue.severity);
  const where = issue.range ? `${issue.range.start}-${issue.range.end}` : null;

  return (
    <article className={`audit-card ${severityClass}${selected ? ' selected' : ''}`}>
      <div className="aud-card-head">
        <span className={`aud-pill ${severityClass}`}>{severityLabel}</span>
        <span className="aud-title">Continuity check</span>
        {where && <span className="aud-where">{where}</span>}
      </div>
      <div className="aud-body">
        <div className="aud-line">
          <strong>Model interpretation</strong>
          <span>{issue.message}</span>
        </div>
        {stale ? (
          <p role="status">Evidence changed. Run the audit again before acting.</p>
        ) : issue.verification === 'disputed' ? (
          <p role="status">
            Disputed evidence. Review both sources before changing the manuscript.
          </p>
        ) : blocked && !legacyRanges ? (
          <p>
            {locations.length
              ? 'Passage located. The evidence does not support a correction.'
              : 'Passages could not be verified. Review only.'}
          </p>
        ) : !blocked ? (
          <p>Quotations match the sources. Check whether the accounts can both be true.</p>
        ) : null}
        {!stale && (!blocked || issue.verification === 'disputed') && (
          <SourceEvidence
            heading="Quoted passages"
            evidence={issue.evidence?.map((anchor) => ({
              anchor,
              reason: blocked ? 'Disputed source' : 'Verified passage',
            }))}
            onOpenCitation={onOpenCitation}
          />
        )}
        {locations.map((anchor, index) => (
          <button
            key={anchor.start + '-' + anchor.end}
            type="button"
            className="audit-diff-toggle audit-locate-toggle"
            disabled={!onSelectIssue}
            onClick={() => onSelectIssue?.(issue.id, anchor.start)}
          >
            {locations.length > 1
              ? 'Show passage ' + (index + 1) + ' in manuscript'
              : 'Show in manuscript'}
          </button>
        ))}
        {legacyRanges && (
          <div className="aud-line">
            <strong>Sources</strong>
            <span>
              {citations.length > 0
                ? citations
                    .map((entry) => entry.section_id + ' (' + entry.start + '–' + entry.end + ')')
                    .join(', ')
                : 'No verified passages'}
            </span>
          </div>
        )}
        {!blocked && issue.claim_kind === 'internal_contradiction' && (
          <div className="aud-line">
            <strong>Check the sequence of events</strong>
            <span>
              Check the time, object and owner in each passage. They may describe different events.
            </span>
            {issue.evidence?.map((a, index) => (
              <details key={index}>
                <summary>Context for source {index + 1}</summary>
                <p>
                  {a.before}
                  <mark>{a.quote}</mark>
                  {a.after}
                </p>
              </details>
            ))}
            {issue.suggested_edit &&
              (accounts.length ? (
                <>
                  <p>
                    Proposed change: {issue.suggested_edit.original_text} →{' '}
                    {issue.suggested_edit.replacement_text}
                  </p>
                  <label>
                    Which account should stand?
                    <select
                      className="field"
                      value={choice}
                      onChange={(event) => choose(event.target.value)}
                    >
                      <option value="">Review both accounts first</option>
                      <option value="keep">Keep the current passage</option>
                      {accounts.map((number) => (
                        <option key={number} value={number}>
                          Use source {number} for this change
                        </option>
                      ))}
                      <option value="both">Both can be true</option>
                    </select>
                  </label>
                </>
              ) : (
                <p>
                  Correction withheld. The other passage does not establish the proposed wording.
                  Review the timeline and revise manually.
                </p>
              ))}
          </div>
        )}
        {issue.suggested_action && (issue.claim_kind !== 'internal_contradiction' || permitted) && (
          <div className="aud-line audit-suggestion">
            <strong>{blocked ? 'Unverified suggestion' : 'Model suggestion'}</strong>
            <span>{issue.suggested_action}</span>
          </div>
        )}
        {issue.suggested_edit && (
          <button
            type="button"
            className="audit-diff-toggle"
            onClick={() => onStageIssueEdit?.(issue)}
            disabled={blocked || !permitted || !onStageIssueEdit}
          >
            View diff in manuscript
          </button>
        )}
        {!stale &&
          legacyRanges &&
          (citations && citations.length > 1
            ? citations.map((citation, index) => (
                <button
                  key={`${citation.start}-${citation.end}`}
                  type="button"
                  className="audit-diff-toggle audit-locate-toggle"
                  onClick={() => onSelectIssue?.(issue.id, citation.start)}
                  disabled={!onSelectIssue}
                >
                  Show passage {index + 1} in manuscript
                </button>
              ))
            : issue.range && (
                <button
                  type="button"
                  className="audit-diff-toggle audit-locate-toggle"
                  onClick={() => onSelectIssue?.(issue.id)}
                  disabled={!onSelectIssue}
                >
                  Show in manuscript
                </button>
              ))}
        {candidate && review && <QueueImport review={review} candidate={candidate} />}
        {onUpdateIssueState && (
          <small>Plan revision saves this question for later without approving a change.</small>
        )}
        {onUpdateIssueState && (
          <div className="audit-state-actions" aria-label="Continuity issue state actions">
            <button
              type="button"
              disabled={blocked}
              onClick={() => onUpdateIssueState(issue, 'resolved')}
            >
              Resolve
            </button>
            <button
              type="button"
              disabled={blocked}
              onClick={() => onUpdateIssueState(issue, 'ignored')}
            >
              Ignore
            </button>
            <button
              type="button"
              disabled={blocked}
              onClick={() => onUpdateIssueState(issue, 'planned_revision')}
            >
              Plan revision
            </button>
          </div>
        )}
      </div>
    </article>
  );
}

/**
 * Renders or coordinates Audit Route Trace for the Continuity audit UI flow.
 */
function AuditRouteTrace({ result }: { result: ContinuityAuditResponse }) {
  const phases = result.phase_trace ?? [];
  if (!result.route_mode && phases.length === 0) return null;
  return (
    <section className="audit-route-trace" aria-label="Continuity audit route">
      <div className="audit-section-head">
        <span>Route</span>
        <span>{result.route_mode === 'decomposed' ? 'Decomposed' : 'Direct'}</span>
      </div>
      {result.route_reason && <p>{result.route_reason}</p>}
      {phases.length > 0 && (
        <div className="audit-phase-list">
          {phases.map((phase, index) => (
            <div key={`${phase.phase}-${phase.pass_number}-${index}`} className="audit-phase">
              <strong>{phaseLabel(phase.phase)}</strong>
              <span>{phase.summary}</span>
              <small>
                Pass {phase.pass_number || 1}
                {phase.bounded_target ? ` · ${phase.bounded_target}` : ''}
                {' · '}
                {phase.task_elapsed_seconds}s task · {phase.overall_elapsed_seconds}s overall
              </small>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

/**
 * Renders or coordinates phase Label for the Continuity audit UI flow.
 */
function phaseLabel(phase: string): string {
  return phase
    .split('_')
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(' ');
}

/**
 * Renders or coordinates Audit Retrieval Trace for the Continuity audit UI flow.
 */
function AuditRetrievalTrace({ steps }: { steps: AssistantRetrievalStep[] }) {
  const [expanded, setExpanded] = useState(false);
  if (steps.length === 0) return null;
  const requestedCount = steps.reduce((total, step) => total + step.requested_documents.length, 0);

  return (
    <section
      className="assistant-retrieval continuity-retrieval"
      aria-label="Continuity source requests"
    >
      <button
        type="button"
        className="assistant-retrieval-head"
        onClick={() => setExpanded((value) => !value)}
        aria-expanded={expanded}
      >
        <span>Requested sources</span>
        <span>
          {requestedCount} source{requestedCount === 1 ? '' : 's'} · {steps.length} pass
          {steps.length === 1 ? '' : 'es'}
        </span>
      </button>
      {expanded && (
        <div className="assistant-retrieval-steps">
          {steps.map((step) => (
            <div key={`continuity-pass-${step.pass_number}`} className="assistant-retrieval-step">
              <div className="assistant-retrieval-step-head">
                <span>Pass {step.pass_number}</span>
                <small>{step.continued ? 'Loaded and continued' : 'No further request'}</small>
              </div>
              <div className="assistant-retrieval-docs">
                {step.requested_documents.map((document) => (
                  <div
                    key={`${step.pass_number}-${document.story_id}-${document.document_id}`}
                    className="assistant-retrieval-doc"
                  >
                    <span>{document.title}</span>
                    <small>
                      {document.story_id}/{document.document_id} ·{' '}
                      {document.resolution.replace(/_/g, ' ')}
                    </small>
                    {document.reason && <small>{document.reason}</small>}
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

/**
 * Renders or coordinates audit Summary Text for the Continuity audit UI flow.
 */
function auditSummaryText(result: ContinuityAuditResponse): string | null {
  const text = result.parsed_response.user_visible_text?.trim();
  if (!text || looksLikeRawModelMarkup(text)) {
    return null;
  }
  return text;
}

/**
 * Renders or coordinates looks Like Raw Model Markup for the Continuity audit UI flow.
 */
function looksLikeRawModelMarkup(text: string): boolean {
  return /<\|?tool_|<tool_|request_context_documents\s*\{|document_ids\s*:\s*\[/i.test(text);
}
