/** Local world knowledge review. A proposal and an author decision are separate guarded writes. */
import { useEffect, useMemo, useRef, useState, type ComponentRef, type FormEvent } from 'react';
import { orderedYear, readFactTiming } from './chronology';
import { useDraftSession, usePrivateDraft } from '../workspace/private-drafts';
import {
  dateInputs,
  describeFactEdit,
  factDraftIdentity,
  type FactEdit,
  type ProposalInputs,
} from './fact-drafts';
import { FactDateFields, FactTimingEditor } from './fact-timing';
import { useFactSupport } from './fact-authority';
import { FactDecision } from './fact-decision';
import type { EvidenceAnchor, ScenePolicy } from '../search/story-memory.types';
import { readWorldEntry, reviewWorldFact } from './edit-world-entries.api';
import type { WorldEntryDetails } from './edit-world-entries.types';
import { FactConnectionEditor, FactConnectionSummary } from './fact-connections';
import { entryLabels, readConnections } from './fact-connections.store';

/** The shell owns editor dirty state and source navigation, while this panel owns the loaded review. */
interface WorldFactReviewProps {
  owner?: import('./edit-world-entries.api').WorldOwner;
  projectPath: string;
  entryId: string;
  dirty: boolean;
  loadedDocuments?: import('../search/project-search.types').SearchLoadedDocument[];
  diskVersion?: string | null;
  onSaved: (saved: WorldEntryDetails) => void;
  onOpenSource: (anchor: EvidenceAnchor) => void;
  focusAnchor?: EvidenceAnchor | null;
  sourceAnchor?: EvidenceAnchor | null;
  scene?: ScenePolicy;
}

/** Switching targets discards late reads and never transfers a typed proposal to a different owner. */
export function WorldFactReview(props: WorldFactReviewProps) {
  return <FactSession key={JSON.stringify([props.projectPath, props.entryId])} {...props} />;
}

/** Read current metadata on demand. A stale response cannot replace a newer decision or dirty editor. */
function FactSession({
  owner,
  projectPath,
  entryId,
  dirty,
  diskVersion,
  loadedDocuments,
  onSaved,
  onOpenSource,
  focusAnchor,
  sourceAnchor,
  scene,
}: WorldFactReviewProps) {
  const [details, setDetails] = useState<WorldEntryDetails | null>(null);
  const supportFor = useFactSupport(projectPath, details, loadedDocuments);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const [refresh, setRefresh] = useState(0);
  const session = useDraftSession();
  const identity = factDraftIdentity(projectPath, owner, entryId);
  const [proposal, setProposal, clearProposal] = usePrivateDraft<ProposalInputs>(
    'proposal:' + identity,
    'World fact proposal',
  );
  const [selection, setSelection, clearEdit] = usePrivateDraft<FactEdit>(
    'fact-edit:' + identity,
    'World fact timing or connections',
  );
  const citation = proposal?.attached ?? sourceAnchor;
  const proposalForm = useRef<ComponentRef<'form'>>(null);
  useEffect(() => {
    // Keep the same DOM while typing, including during a concurrent save acknowledgement.
    if (!proposal) proposalForm.current?.reset();
  }, [proposal]);
  const editing = selection && selection.version === details?.disk_version ? selection.id : null;
  const [dateError, setDateError] = useState('');
  const [assessed, setAssessed] = useState('');
  const target = useRef<HTMLElement | null>(null);
  const sequence = useRef({ version: 0 });
  const projectId = owner?.project_id;
  const resolvedRoot = owner?.resolved_root;
  const mode = scene?.mode;
  const cutoff = scene?.cutoff;
  const cutoffOrder = scene?.cutoff_order;
  const viewpoint = scene?.viewpoint_id;
  const policy = JSON.stringify([mode, cutoff, cutoffOrder, viewpoint]);
  const entries = useMemo(
    () => (details ? entryLabels(details) : new Map<string, string>()),
    [details],
  );
  const ambiguous = useMemo(() => {
    const seen = new Set<string>();
    const repeated = new Set<string>();
    for (const fact of details?.facts ?? []) {
      if (!fact.id) continue;
      if (seen.has(fact.id)) repeated.add(fact.id);
      seen.add(fact.id);
    }
    return repeated;
  }, [details]);
  /** Keep raw strings for incomplete inputs. A checked attachment captures the reviewed source. */
  function capture(form: ComponentRef<'form'>) {
    const data = new window.FormData(form);
    setProposal({
      predicate: String(data.get('predicate') ?? ''),
      value: String(data.get('value') ?? ''),
      source: String(data.get('source') ?? ''),
      attached: data.has('attach') ? (citation ?? null) : null,
      ...dateInputs(data),
    });
  }

  useEffect(() => {
    const token = sequence.current;
    const current = ++token.version;
    void readWorldEntry(
      projectPath,
      entryId,
      mode
        ? {
            mode,
            cutoff,
            ...(cutoffOrder == null ? {} : { cutoff_order: cutoffOrder }),
            viewpoint_id: viewpoint,
          }
        : undefined,
      projectId ? { project_id: projectId, resolved_root: resolvedRoot } : undefined,
    )
      .then((record) => {
        if (current !== token.version) return;
        if (record.entry.id !== entryId || (projectId && record.entry.project_id !== projectId))
          throw new Error('The selected world entry changed.');
        setDetails(record);
        setAssessed(policy);
        setError('');
        setBusy(false);
      })
      .catch((err: unknown) => {
        if (current === token.version) {
          setError(String(err));
          setBusy(false);
        }
      });
    return () => {
      token.version++;
    };
  }, [
    projectPath,
    projectId,
    resolvedRoot,
    entryId,
    diskVersion,
    refresh,
    mode,
    cutoff,
    cutoffOrder,
    viewpoint,
    policy,
  ]);

  const anchor =
    focusAnchor?.source.kind === 'world_fact' && focusAnchor.source.document_id === entryId
      ? focusAnchor
      : null;
  useEffect(() => {
    if (anchor && details) target.current?.focus();
  }, [anchor, details]);
  const candidates = anchor ? (details?.facts.filter((f) => f.id === anchor.field) ?? []) : [];
  const matching = candidates.length === 1 ? candidates[0] : null;
  const wording = matching ? matching.predicate + ': ' + matching.value : '';
  // The parent verified the anchor before navigation. Recheck the rendered field after loading, too.
  const verified = Boolean(
    anchor &&
    matching &&
    anchor.source.project_id === details?.entry.project_id &&
    wording.slice(anchor.start, anchor.end) === anchor.quote &&
    wording.slice(0, anchor.start).endsWith(anchor.before) &&
    wording.slice(anchor.end).startsWith(anchor.after),
  );
  const stale = Boolean(diskVersion && details && diskVersion !== details.disk_version);
  const disabled =
    busy ||
    dirty ||
    stale ||
    !!(selection && !editing) ||
    !details?.disk_version ||
    Boolean(error) ||
    policy !== assessed;
  const mutate = async (decision: Parameters<typeof reviewWorldFact>[3]) => {
    if (disabled || !details?.disk_version) return;
    if (editing && (decision.action !== selection?.kind || decision.fact_id !== editing)) return;
    const token = sequence.current;
    const current = ++token.version;
    setBusy(true);
    setError('');
    setNotice('');
    const finish = session.beginWrite();
    try {
      const saved = await reviewWorldFact(
        projectPath,
        entryId,
        details.disk_version,
        decision,
        loadedDocuments,
        owner,
      );
      if (saved.entry.id !== entryId || (projectId && saved.entry.project_id !== projectId))
        throw new Error('The world entry changed. Refresh facts.');
      // Only the exact submitted draft is acknowledged, even across an unmount and return.
      if (decision.action === 'propose') clearProposal();
      if (decision.action === 'context' || decision.action === 'timing') clearEdit();
      // The shell checks owner and submitted version. It still needs a committed acknowledgement
      // after a tab switch or scene refresh, while late panel updates must remain suppressed.
      onSaved(saved);
      if (current !== token.version) return;
      setDetails(saved);
      setNotice(
        decision.action === 'context'
          ? 'Fact connections saved.'
          : decision.action === 'timing'
            ? 'Fact timing saved.'
            : decision.action === 'propose'
              ? 'Proposed for review.'
              : decision.action === 'accept'
                ? 'Fact accepted.'
                : decision.action === 'withdraw'
                  ? 'Fact withdrawn. The record remains in revision history.'
                  : 'Fact rejected.',
      );
      // A save responds with author research. Wait for a fresh scene assessment before
      // displaying knowledge or eligibility at the selected year and viewpoint.
      if (mode === 'scene') {
        setAssessed('');
        setRefresh((r) => r + 1);
      }
    } catch (err: unknown) {
      if (current === token.version) setError(String(err));
    } finally {
      finish();
      if (current === token.version) setBusy(false);
    }
  };
  const propose = (event: FormEvent<ComponentRef<'form'>>) => {
    event.preventDefault();
    const data = new window.FormData(event.currentTarget);
    const text = (key: string) => String(data.get(key) ?? '').trim();
    const timing = readFactTiming(data);
    if (typeof timing === 'string') {
      setDateError(timing);
      return;
    }
    setDateError('');
    void mutate({
      action: 'propose',
      predicate: text('predicate'),
      value: text('value'),
      source: text('source'),
      ...timing,
      provenance: proposal?.attached ?? null,
    });
  };
  return (
    <section
      className="ctx-body"
      aria-label="World fact review"
      style={{ overflowWrap: 'anywhere', minWidth: 0 }}
    >
      <h3>World facts</h3>
      <p className="ctx-sub">
        {scene?.mode === 'scene'
          ? 'Scene year ' + orderedYear(scene.cutoff, scene.cutoff_order, 'unknown')
          : 'Author research'}{' '}
        {mode === 'scene' &&
          (viewpoint
            ? ' · ' + (entries.get(viewpoint) ?? 'Unknown viewpoint')
            : ' · No viewpoint selected')}
      </p>
      {error && (
        <p role="alert" className="world-entry-error">
          {error}
        </p>
      )}
      {dirty && <p>Save or discard the open draft before reviewing facts.</p>}
      {stale && <p role="alert">The entry changed on disk. Reopen it before deciding.</p>}
      <button
        type="button"
        className="rev-act"
        disabled={busy || (!!editing && !error)}
        onClick={() => {
          setBusy(true);
          setRefresh((r) => r + 1);
        }}
      >
        Refresh facts
      </button>
      {selection && details && !editing && (
        <div role="alert">
          <p>The saved entry changed. Copy these unsaved details before starting a new review.</p>
          <p>
            {selection.id} · {describeFactEdit(selection)}
          </p>
          <button type="button" className="rev-act" onClick={clearEdit}>
            Discard previous fact edit
          </button>
        </div>
      )}
      <p role="status">{busy ? 'Updating facts…' : notice}</p>
      {!details && !error && <p>Loading facts…</p>}
      {details && (
        <>
          {anchor && !verified && (
            <p role="alert">
              The selected fact changed or is ambiguous. Refresh the search result.
            </p>
          )}
          {!details.facts.length && <p>No facts recorded.</p>}
          {details.facts.map((fact, index) => {
            const assessment = policy === assessed ? details.assessments?.[index] : undefined;
            const connections = readConnections(fact);
            const canEdit =
              fact.id &&
              !ambiguous.has(fact.id) &&
              ['accepted', 'canon'].includes(fact.status ?? '');
            const authority = assessment?.classification ?? fact.status ?? 'invalid';
            const provenance = fact.provenance;
            const support = canEdit && provenance ? supportFor(provenance) : null;
            const selected = verified && matching === fact;
            return (
              <article
                className="audit-note"
                key={String(fact.id) + '-' + index}
                tabIndex={-1}
                ref={selected ? target : undefined}
                aria-label={fact.predicate + ' fact'}
              >
                <strong>
                  {selected && anchor ? (
                    <>
                      {wording.slice(0, anchor.start)}
                      <mark>{anchor.quote}</mark>
                      {wording.slice(anchor.end)}
                    </>
                  ) : (
                    fact.predicate + ': ' + fact.value
                  )}
                </strong>
                <div>
                  {authority === 'deprecated' ? 'Withdrawn' : authority.replace(/_/g, ' ')} ·{' '}
                  {orderedYear(fact.valid_from, fact.valid_from_order)} to{' '}
                  {orderedYear(fact.valid_to, fact.valid_to_order, 'unknown')}
                </div>
                <div>Source · {fact.source || 'Unknown'}</div>
                {mode === 'scene' &&
                  (assessment ? (
                    <div>
                      <div>
                        {assessment.eligible
                          ? 'Eligible for this scene'
                          : 'Excluded from this scene'}{' '}
                        ·{' '}
                        {assessment.viewpoint_known
                          ? 'Viewpoint knows this fact'
                          : 'Viewpoint knowledge unconfirmed'}
                      </div>
                      <div>{assessment.reason}</div>
                    </div>
                  ) : (
                    <div>Scene assessment unavailable.</div>
                  ))}
                {mode !== 'scene' && ['invalid', 'disputed'].includes(authority) && (
                  <p>{assessment?.reason ?? 'Review the source before relying on this claim.'}</p>
                )}
                {!connections && (
                  <p role="alert">
                    Cannot read these fact connections. Check the saved record before editing.
                  </p>
                )}
                {connections &&
                  (canEdit && editing === fact.id && selection?.kind === 'timing' ? (
                    <FactTimingEditor
                      inputs={selection.dates}
                      onEdit={(dates) => setSelection({ ...selection, dates })}
                      key={'edit:' + details.disk_version}
                      fact={fact}
                      busy={busy}
                      disabled={disabled}
                      onCancel={() => setSelection(null)}
                      onSave={(timing) =>
                        void mutate({ action: 'timing', fact_id: fact.id!, ...timing })
                      }
                    />
                  ) : canEdit && editing === fact.id && selection?.kind === 'context' ? (
                    <FactConnectionEditor
                      inputs={selection.connections}
                      setDraft={(connections) => setSelection({ ...selection, connections })}
                      key={'edit:' + details.disk_version}
                      projectPath={projectPath}
                      details={details}
                      original={connections}
                      entries={entries}
                      fact={fact}
                      busy={busy}
                      disabled={disabled}
                      onSave={(change) => void mutate(change)}
                      onCancel={() => setSelection(null)}
                    />
                  ) : (
                    <>
                      <FactConnectionSummary
                        value={connections}
                        entries={entries}
                        sources={new Map([[entryId, details]])}
                      />
                      {canEdit && (
                        <button
                          type="button"
                          className="rev-act"
                          disabled={disabled || !!editing}
                          onClick={() => {
                            setNotice('');
                            setSelection({
                              id: fact.id!,
                              version: details.disk_version!,
                              kind: 'context',
                            });
                          }}
                        >
                          Edit connections
                        </button>
                      )}
                      {canEdit && (
                        <button
                          type="button"
                          className="rev-act"
                          disabled={disabled || !!editing}
                          onClick={() => {
                            setNotice('');
                            setSelection({
                              id: fact.id!,
                              version: details.disk_version!,
                              kind: 'timing',
                            });
                          }}
                        >
                          Edit timing
                        </button>
                      )}
                    </>
                  ))}
                {provenance && (
                  <>
                    <blockquote>{provenance.quote}</blockquote>
                    {support && (
                      <>
                        <div>Saved citation · {support.saved}</div>
                        {support.draft && <div>Open draft · {support.draft}</div>}
                      </>
                    )}
                    <button
                      type="button"
                      className="rev-act"
                      onClick={() => onOpenSource(provenance)}
                    >
                      Open source · {provenance.title}
                    </button>
                  </>
                )}
                {(canEdit || authority === 'proposed') && fact.id && !ambiguous.has(fact.id) && (
                  <FactDecision
                    key={'decision-' + details.disk_version}
                    fact={fact}
                    facts={details.facts}
                    disabled={disabled || !!editing}
                    decide={(action) => void mutate({ action, fact_id: fact.id! })}
                  />
                )}
              </article>
            );
          })}
          <form
            aria-label="Propose a world fact"
            ref={proposalForm}
            onChange={(event) => capture(event.currentTarget)}
            onSubmit={propose}
          >
            <label className="field">
              Fact predicate
              <input name="predicate" required defaultValue={proposal?.predicate ?? ''} />
            </label>
            <label className="field">
              Fact value
              <input name="value" required defaultValue={proposal?.value ?? ''} />
            </label>
            <label className="field">
              Named source
              <input
                name="source"
                required
                defaultValue={proposal?.source ?? sourceAnchor?.title ?? ''}
              />
            </label>
            {citation && (
              <label>
                <input type="checkbox" name="attach" defaultChecked={!!proposal?.attached} />
                Attach source quotation · {citation.quote}
              </label>
            )}
            <FactDateFields inputs={proposal ?? undefined} />
            {dateError && <p role="alert">{dateError}</p>}
            <button type="submit" className="rev-act" disabled={disabled || !!editing}>
              Propose fact
            </button>
            {proposal && (
              <button
                className="rev-act"
                type="button"
                disabled={busy}
                onClick={() => {
                  clearProposal();
                  setDateError('');
                }}
              >
                Discard proposal draft
              </button>
            )}
          </form>
        </>
      )}
    </section>
  );
}
