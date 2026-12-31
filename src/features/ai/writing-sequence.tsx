/** Author-controlled checklist for isolated continuation requests. Future directions never enter the request. */
import { useEffect, useRef, useState, type ComponentRef } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import { planningOwner } from '../planning/library';
import type { PlanData } from '../planning/types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { freshWritingDraft, type ChapterDirections } from './writing-drafts';
import './writing-sequence.css';

/** A copied beat is editable text only. It never grants permission to read or send the plan. */
type Choice = { label: string; text: string };

/** Load saved beats only on demand, excluding cross-story disclosures, overviews, and track notes. */
function BeatPicker({
  workspace,
  storyId,
  onCopy,
}: {
  workspace: ProjectWorkspace;
  storyId: string;
  onCopy: (text: string) => void;
}) {
  const [choices, setChoices] = useState<Choice[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [selected, setSelected] = useState('');
  const [filter, setFilter] = useState('');
  const [offset, setOffset] = useState(0);
  const query = filter.trim().toLowerCase();
  const rows = choices?.filter((item) => item.label.toLowerCase().includes(query)) ?? [];
  const current = selected ? rows[Number(selected)] : undefined;
  /** Ask the desktop for this project's saved snapshot only when the author requests it. */
  async function load() {
    if (loading) return;
    setLoading(true);
    setError('');
    setSelected('');
    setFilter('');
    setOffset(0);
    setChoices(null);
    try {
      if (!workspace.resolved_root) throw Error();
      const snapshot = await invokeCommand<{ data: PlanData; version: string }>('read_planning', {
        owner: planningOwner(workspace),
      });
      if (!snapshot.version || !Array.isArray(snapshot.data?.tracks)) throw Error();
      setChoices(
        snapshot.data.tracks
          .filter((track) => track.story_id === storyId)
          .flatMap((track) =>
            track.beats.map((beat) => ({
              label: track.title + ' / ' + beat.title,
              text: [beat.title, beat.notes].filter((text) => text?.trim()).join('\n'),
            })),
          ),
      );
    } catch {
      setError('Saved planning beats could not be read. Retry or write your own directions.');
    } finally {
      setLoading(false);
    }
  }
  return (
    <div className="step-beats">
      <button type="button" className="btn" onClick={() => void load()} disabled={loading}>
        {loading ? 'Loading beats…' : choices ? 'Refresh saved beats' : 'Choose saved beat'}
      </button>
      {error && <p role="alert">{error}</p>}
      {choices?.length === 0 && <p>No saved beats owned by this story.</p>}
      {!!choices?.length && (
        <>
          {choices.length > 60 && (
            <label className="field">
              Filter beats by track or title
              <input
                type="search"
                value={filter}
                onChange={(event) => {
                  setFilter(event.target.value);
                  setOffset(0);
                  setSelected('');
                }}
              />
            </label>
          )}
          <label className="field">
            Saved planning beat
            <select value={selected} onChange={(event) => setSelected(event.target.value)}>
              <option value="">Choose a beat…</option>
              {rows.slice(offset, offset + 60).map((choice, index) => (
                <option key={index + offset} value={String(index + offset)}>
                  {choice.label}
                </option>
              ))}
            </select>
          </label>
          {rows.length > 60 && (
            <div className="step-actions">
              <button
                type="button"
                className="btn"
                disabled={!offset}
                onClick={() => {
                  setSelected('');
                  setOffset(offset - 60);
                }}
              >
                Previous beats
              </button>
              <span>
                {offset + 1}–{Math.min(rows.length, offset + 60)} of {rows.length}
              </span>
              <button
                type="button"
                className="btn"
                disabled={offset + 60 >= rows.length}
                onClick={() => {
                  setSelected('');
                  setOffset(offset + 60);
                }}
              >
                Next beats
              </button>
            </div>
          )}
          {current && (
            <>
              <pre>{current.text}</pre>
              <p>
                Copies just this saved title and notes. Edit the copy before review. Later plan
                changes will not update it.
              </p>
              <button
                className="btn"
                type="button"
                onClick={() => {
                  onCopy(current.text);
                  setSelected('');
                }}
              >
                Copy beat into directions
              </button>
            </>
          )}
        </>
      )}
    </div>
  );
}

/** The shell owns the session and captures the editor cursor anew for every requested step. */
interface Props {
  workspace: ProjectWorkspace;
  storyId: string;
  title: string;
  value: ChapterDirections;
  update: (change: (current: ChapterDirections) => ChapterDirections) => void;
  blocked?: string;
  onReview: (id: string) => boolean;
  onClose: () => void;
}

/** Completion and removal are explicit local operations. No effect or callback runs the next step. */
export function WritingSequence({
  workspace,
  storyId,
  title,
  value,
  update,
  blocked,
  onReview,
  onClose,
}: Props) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [removing, setRemoving] = useState('');
  const [error, setError] = useState('');
  useEffect(() => {
    const node = dialog.current;
    node?.showModal();
    return () => node?.close();
  }, []);
  const complete = value.steps.filter((step) => step.done).length;
  /** Give each editable copy its own identity so deleting another step cannot retarget a retry. */
  function add() {
    if (!value.pending.trim()) return;
    const step = {
      id: globalThis.crypto.randomUUID(),
      draft: { ...freshWritingDraft, brief: value.pending },
      done: false,
    };
    update((state) => ({ ...state, pending: '', steps: [...state.steps, step] }));
  }
  return (
    <dialog
      className="modal ai-operation-review writing-brief writing-sequence"
      ref={dialog}
      aria-labelledby="writing-sequence-heading"
      onCancel={onClose}
      onKeyDown={(event) => event.stopPropagation()}
    >
      <header className="modal-head">
        <h2 id="writing-sequence-heading">Draft in steps</h2>
        <span className="sub">{title}</span>
      </header>
      <div className="modal-body">
        <p>
          Private to this chapter while the project stays open. Closing the project clears these
          directions.
        </p>
        <p>
          Place the cursor in the manuscript before review. Only the step you choose goes to request
          review. Accept or reject each edit in the editor, then mark your own progress here.
        </p>
        <BeatPicker
          workspace={workspace}
          storyId={storyId}
          onCopy={(text) =>
            update((state) => ({
              ...state,
              pending: [state.pending, text].filter(Boolean).join('\n'),
            }))
          }
        />
        <label className="field">
          Step directions
          <textarea
            rows={3}
            value={value.pending}
            placeholder="What should happen in this passage?"
            onChange={(event) => {
              const pending = event.target.value;
              update((state) => ({ ...state, pending }));
            }}
          />
        </label>
        <div className="step-actions">
          <button className="btn" type="button" disabled={!value.pending.trim()} onClick={add}>
            Add step
          </button>
          <span role="status">
            {complete} of {value.steps.length} marked done
          </span>
        </div>
        {blocked && <p role="status">{blocked}</p>}
        {error && <p role="alert">{error}</p>}
        {value.steps.map((step, index) => {
          const number = index + 1;
          return (
            <section className="writing-step" key={step.id} aria-label={'Step ' + number}>
              <label className="field">
                Step {number}
                {step.done ? ' · Done' : ''}
                <textarea
                  rows={2}
                  disabled={step.done}
                  value={step.draft.brief}
                  onChange={(event) => {
                    const brief = event.target.value;
                    update((state) => ({
                      ...state,
                      steps: state.steps.map((row) =>
                        row.id === step.id ? { ...row, draft: { ...row.draft, brief } } : row,
                      ),
                    }));
                  }}
                />
              </label>
              <div className="step-actions">
                {!step.done && (
                  <button
                    className="btn primary"
                    type="button"
                    disabled={!!blocked || !step.draft.brief.trim()}
                    onClick={() => {
                      if (!onReview(step.id))
                        setError(
                          'Close this window and place one cursor in the chapter without selecting text. Your directions are kept here.',
                        );
                    }}
                  >
                    Review step {number} at cursor
                  </button>
                )}
                <button
                  className="btn"
                  type="button"
                  onClick={() =>
                    update((state) => ({
                      ...state,
                      steps: state.steps.map((row) =>
                        row.id === step.id ? { ...row, done: !row.done } : row,
                      ),
                    }))
                  }
                >
                  {step.done ? 'Reopen step ' + number : 'Mark step ' + number + ' done'}
                </button>
                {removing === step.id ? (
                  <>
                    <button className="btn" type="button" onClick={() => setRemoving('')}>
                      Keep step
                    </button>
                    <button
                      className="btn"
                      type="button"
                      onClick={() => {
                        update((state) => ({
                          ...state,
                          steps: state.steps.filter((row) => row.id !== step.id),
                        }));
                        setRemoving('');
                      }}
                    >
                      Confirm removal of step {number}
                    </button>
                  </>
                ) : (
                  <button className="btn-ghost" type="button" onClick={() => setRemoving(step.id)}>
                    Remove step {number}
                  </button>
                )}
              </div>
            </section>
          );
        })}
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn" onClick={onClose}>
          Close and keep steps
        </button>
      </footer>
    </dialog>
  );
}
