/** Edit and compare the knowledge, relationships and direct causes recorded on one accepted fact. */
import { useEffect, useRef, useState, type ComponentRef } from 'react';
import { TimeOrderField } from './time-order-field';
import { orderedYear } from './chronology';
import { readWorldEntry } from './edit-world-entries.api';
import type {
  FactStoryContext,
  WorldEntryDetails,
  WorldEntryFactDraft,
} from './edit-world-entries.types';
import {
  causeCandidates,
  reviewConnections,
  type CauseSource,
  type CauseSources,
  type ContextChange,
} from './fact-connections.store';
import './fact-connections.css';

/** Show the selected fact and its source together, even when two causes share a predicate. */
function evidence(fact: WorldEntryFactDraft) {
  return [
    fact.predicate + ': ' + fact.value,
    fact.source,
    fact.valid_from != null ? 'from ' + orderedYear(fact.valid_from, fact.valid_from_order) : '',
  ]
    .filter(Boolean)
    .join(' · ');
}

/** Preserve missing owners visibly and distinguish unrestricted knowledge from a known viewpoint. */
export function FactConnectionSummary({
  value,
  entries,
  sources,
  showEmpty = false,
}: {
  value: FactStoryContext;
  entries: Map<string, string>;
  sources: CauseSources;
  showEmpty?: boolean;
}) {
  const name = (id: string) => entries.get(id) ?? 'Missing entry (' + id + ')';
  return (
    <div className="fact-links">
      {value.known_by.map((row, i) => (
        <div key={'k' + i}>
          Known by {name(row.entry_id)} from year {orderedYear(row.learned_year, row.learned_order)}
        </div>
      ))}
      {!value.known_by.length && showEmpty && (
        <div>No viewpoint restriction. Knowledge is unrecorded.</div>
      )}
      {value.relationships.map((row, i) => (
        <div key={'r' + i}>
          Relationship · {row.label} · {name(row.entry_id)}
        </div>
      ))}
      {value.caused_by.map((row, i) => {
        const source = sources.get(row.entry_id);
        const matches =
          source && typeof source !== 'string'
            ? source.facts.filter((item) => item.id === row.fact_id)
            : [];
        return (
          <div key={'c' + i}>
            Caused by · {name(row.entry_id)} ·{' '}
            {matches.length === 1
              ? evidence(matches[0])
              : source
                ? 'Unavailable fact'
                : 'Inspect in connections'}
          </div>
        );
      })}
      {showEmpty && !value.caused_by.length && !value.relationships.length && (
        <div>No relationships or causes.</div>
      )}
    </div>
  );
}

/** Match entries by ID. A missing reference must never turn into the first available entry. */
function EntryPicker({
  label,
  entries,
  value,
  onChange,
  exclude,
}: {
  label: string;
  entries: Map<string, string>;
  value: string;
  onChange: (id: string) => void;
  exclude?: string;
}) {
  return (
    <label className="field">
      {label}
      <select value={value} onChange={(event) => onChange(event.target.value)}>
        <option value="">Choose an entry</option>
        {value && (!entries.has(value) || value === exclude) && (
          <option disabled value={value}>
            Unavailable · {value}
          </option>
        )}
        {Array.from(
          entries,
          ([id, name]) =>
            id !== exclude && (
              <option key={id} value={id}>
                {name}
              </option>
            ),
        )}
      </select>
    </label>
  );
}

/** The fact card owns the disk version. Remount this form whenever that version changes. */
export function FactConnectionEditor({
  inputs,
  setDraft,
  projectPath,
  details,
  fact,
  entries,
  original,
  disabled,
  busy,
  onSave,
  onCancel,
}: {
  projectPath: string;
  details: WorldEntryDetails;
  fact: WorldEntryFactDraft;
  entries: Map<string, string>;
  original: FactStoryContext;
  inputs?: FactStoryContext;
  setDraft: (draft: FactStoryContext) => void;
  disabled: boolean;
  busy: boolean;
  onSave: (change: ContextChange) => void;
  onCancel: () => void;
}) {
  const draft = inputs ?? original;
  const [review, setReview] = useState<ContextChange | null>(null);
  const [error, setError] = useState('');
  const [external, setExternal] = useState<CauseSources>(new Map());
  const owner = details.entry.id;
  const sources = new Map(external).set(owner, details);
  const heading = useRef<ComponentRef<'h4'>>(null);
  const sourceIds = JSON.stringify(
    [...new Set(draft.caused_by.map((row) => row.entry_id))].filter(
      (id) => id !== owner && entries.has(id),
    ),
  );
  useEffect(() => {
    heading.current?.focus();
  }, [review]);

  // Read only causes selected by the author. Use a single outstanding read, ignore late
  // responses after navigation and pin the versions inspected before the confirmation.
  useEffect(() => {
    let active = true;
    async function load() {
      const ids: string[] = JSON.parse(sourceIds);
      for (const id of ids) {
        if (external.has(id)) continue;
        let result: CauseSource | string;
        try {
          const response = await readWorldEntry(projectPath, id, undefined, details.workspace);
          if (
            response.entry.id !== id ||
            response.entry.project_id !== details.entry.project_id ||
            !response.disk_version
          )
            throw Error('Cause belongs to another entry or lacks a saved version.');
          const { entry, facts, assessments, disk_version } = response;
          result = { entry, facts, assessments, disk_version };
        } catch {
          result = 'Cannot read this source. Remove the link or retry.';
        }
        if (!active) return;
        setExternal((old) => new Map(old).set(id, result));
        // The next effect starts from the updated map to avoid duplicate requests.
        return;
      }
    }
    void load();
    return () => {
      active = false;
    };
  }, [projectPath, details.entry.project_id, details.workspace, sourceIds, external]);

  /** Empty lists are intentional removals. Only the second action submits the reviewed data. */
  function prepare() {
    const result = reviewConnections(owner, fact, draft, entries, sources);
    if (typeof result === 'string') {
      setError(result);
      return;
    }
    setError('');
    setReview(result);
  }
  const { known_by, relationships, caused_by } = draft;
  return (
    <div className="fact-connections">
      <h4 tabIndex={-1} ref={heading}>
        {review ? 'Review connections' : 'Fact connections'}
      </h4>
      {review ? (
        <>
          <strong>Before</strong>
          <FactConnectionSummary value={original} entries={entries} sources={sources} showEmpty />
          <strong>After</strong>
          <FactConnectionSummary
            value={review.story_context}
            entries={entries}
            sources={sources}
            showEmpty
          />
          <div>
            <button
              type="button"
              className="rev-act"
              disabled={busy}
              onClick={() => setReview(null)}
            >
              Back to editing
            </button>
            <button
              type="button"
              className="rev-act"
              disabled={disabled}
              onClick={() => onSave(review)}
            >
              Save connections
            </button>
          </div>
        </>
      ) : (
        <>
          <fieldset disabled={busy} onChange={() => setError('')}>
            <legend>Character knowledge</legend>
            <p>
              Only listed viewpoints can use this fact from the time shown. Leave this list empty to
              make it unrestricted. An unknown learning order cannot confirm knowledge earlier in
              the same year.
            </p>
            {known_by.map((row, i) => {
              const change = (next: typeof row) =>
                setDraft({ ...draft, known_by: known_by.map((old, j) => (i === j ? next : old)) });
              return (
                <div className="fact-link-row" key={i}>
                  <EntryPicker
                    label={'Character ' + (i + 1)}
                    entries={entries}
                    value={row.entry_id}
                    onChange={(entry_id) => change({ ...row, entry_id })}
                  />
                  <label className="field">
                    Learned in year
                    <input
                      type="number"
                      step="1"
                      min={fact.valid_from ?? -2147483648}
                      max="2147483647"
                      value={Number.isNaN(row.learned_year) ? '' : row.learned_year}
                      onChange={(e) =>
                        change({
                          ...row,
                          learned_year: e.target.valueAsNumber,
                          ...(e.target.value === '' ? { learned_order: null } : {}),
                        })
                      }
                    />
                  </label>
                  <TimeOrderField
                    label="Learned at order"
                    value={row.learned_order}
                    disabled={!Number.isInteger(row.learned_year)}
                    onChange={(learned_order) => change({ ...row, learned_order })}
                  />
                  <button
                    type="button"
                    className="rev-act"
                    onClick={() =>
                      setDraft({ ...draft, known_by: known_by.filter((_, j) => j !== i) })
                    }
                  >
                    Remove character {i + 1}
                  </button>
                </div>
              );
            })}
            <button
              type="button"
              className="rev-act"
              disabled={known_by.length >= 64}
              onClick={() =>
                setDraft({ ...draft, known_by: [...known_by, { entry_id: '', learned_year: NaN }] })
              }
            >
              Add character
            </button>
          </fieldset>
          <fieldset disabled={busy} onChange={() => setError('')}>
            <legend>Relationships</legend>
            {relationships.map((row, i) => {
              const change = (next: typeof row) =>
                setDraft({
                  ...draft,
                  relationships: relationships.map((old, j) => (i === j ? next : old)),
                });
              return (
                <div className="fact-link-row" key={i}>
                  <EntryPicker
                    label={'Related entry ' + (i + 1)}
                    entries={entries}
                    value={row.entry_id}
                    exclude={owner}
                    onChange={(entry_id) => change({ ...row, entry_id })}
                  />
                  <label className="field">
                    Relationship from {details.entry.name}
                    <input
                      value={row.label}
                      onChange={(e) => change({ ...row, label: e.target.value })}
                    />
                  </label>
                  <button
                    type="button"
                    className="rev-act"
                    onClick={() =>
                      setDraft({ ...draft, relationships: relationships.filter((_, j) => j !== i) })
                    }
                  >
                    Remove relationship {i + 1}
                  </button>
                </div>
              );
            })}
            <button
              type="button"
              className="rev-act"
              disabled={relationships.length >= 64 || entries.size < 2}
              onClick={() =>
                setDraft({
                  ...draft,
                  relationships: [...relationships, { entry_id: '', label: '' }],
                })
              }
            >
              Add relationship
            </button>
          </fieldset>
          <fieldset disabled={busy} onChange={() => setError('')}>
            <legend>Causes</legend>
            {caused_by.map((row, i) => {
              const change = (next: typeof row) =>
                setDraft({
                  ...draft,
                  caused_by: caused_by.map((old, j) => (i === j ? next : old)),
                });
              const source = sources.get(row.entry_id);
              const options =
                source && typeof source !== 'string' ? causeCandidates(owner, fact, source) : [];
              const selected = options.find((item) => item.id === row.fact_id);
              return (
                <div className="fact-link-row" key={i}>
                  <EntryPicker
                    label={'Cause entry ' + (i + 1)}
                    entries={entries}
                    value={row.entry_id}
                    onChange={(entry_id) => change({ entry_id, fact_id: '' })}
                  />
                  {typeof source === 'string' ? (
                    <p role="alert">
                      {source}{' '}
                      <button
                        type="button"
                        className="rev-act"
                        onClick={() =>
                          setExternal((old) => {
                            const next = new Map(old);
                            next.delete(row.entry_id);
                            return next;
                          })
                        }
                      >
                        Retry source
                      </button>
                    </p>
                  ) : source ? (
                    <>
                      <label className="field">
                        Causing fact {i + 1}
                        <select
                          value={row.fact_id}
                          onChange={(e) => change({ ...row, fact_id: e.target.value })}
                        >
                          <option value="">Choose an accepted fact</option>
                          {row.fact_id && !selected && (
                            <option value={row.fact_id} disabled>
                              Unavailable fact
                            </option>
                          )}
                          {options.map((item) => (
                            <option key={item.id} value={item.id!}>
                              {evidence(item)}
                            </option>
                          ))}
                        </select>
                      </label>
                      {!options.length && <p>No eligible cause in this entry.</p>}
                      {selected && <p>{evidence(selected)}</p>}
                    </>
                  ) : (
                    row.entry_id &&
                    entries.has(row.entry_id) && <p role="status">Reading source…</p>
                  )}
                  <button
                    type="button"
                    className="rev-act"
                    onClick={() =>
                      setDraft({ ...draft, caused_by: caused_by.filter((_, j) => j !== i) })
                    }
                  >
                    Remove cause {i + 1}
                  </button>
                </div>
              );
            })}
            <button
              type="button"
              className="rev-act"
              disabled={caused_by.length >= 64}
              onClick={() =>
                setDraft({ ...draft, caused_by: [...caused_by, { entry_id: owner, fact_id: '' }] })
              }
            >
              Add cause
            </button>
          </fieldset>
          {error && <p role="alert">{error}</p>}
          <button
            type="button"
            className="rev-act"
            disabled={disabled || JSON.stringify(draft) === JSON.stringify(original)}
            onClick={prepare}
          >
            Review connections
          </button>
        </>
      )}
      <button className="rev-act" type="button" disabled={busy} onClick={onCancel}>
        Cancel connections
      </button>
    </div>
  );
}
