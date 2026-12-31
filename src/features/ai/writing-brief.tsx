/** Collect directions locally before the separate, source-bound AI approval step. */
import { type ComponentRef, useEffect, useRef, useState, type ReactNode } from 'react';
import { defaultSelectionInstruction } from './selection-ai-actions.store';
import type { SelectionAiWorkflow } from './selection-ai-actions.types';
import type { AiScope } from './ai-operation';
import { freshWritingDraft, type WritingDraft } from './writing-drafts';
import './writing-brief.css';

/** A one-request brief. Reopening the dialog never reuses a previous disclosure. */
export interface WritingDirections {
  workflow: SelectionAiWorkflow;
  instruction: string;
  maxWords?: number;
  includeFollowing?: boolean;
  excerpt?: AiScope['selection_context'];
  writingGuides?: AiScope['writing_guides'];
}

const presets = {
  rewrite: 'Custom revision',
  dialogue: 'Tighten dialogue',
  atmosphere: 'Deepen atmosphere',
  expand: 'Expand',
  condense: 'Condense',
} as const;

/** Keep the author’s own brief independent from preset changes. */
function direction(preset: keyof typeof presets | 'continue') {
  if (preset === 'dialogue')
    return 'Tighten the dialogue. Preserve each speaker’s facts, distinctive phrasing, intent and subtext. Cut unnecessary filler without adding dialogue or events.';
  if (preset === 'atmosphere')
    return 'Deepen the atmosphere through precise sensory details consistent with the viewpoint. Keep events, setting, character knowledge and chronology intact.';
  return defaultSelectionInstruction(preset);
}

/** Present the actual target, editable brief and the initial context choice. */
export function WritingBrief({
  selected,
  location,
  guides,
  initialDraft,
  stepNumber,
  cursorPosition,
  onDraft,
  onCancel,
  onReview,
}: {
  selected: string;
  location: string;
  guides: (
    value: WritingDirections['writingGuides'],
    change: (value: WritingDirections['writingGuides']) => void,
  ) => ReactNode;
  initialDraft?: WritingDraft;
  stepNumber?: number;
  cursorPosition?: number;
  onDraft?: (draft: WritingDraft) => void;
  onCancel: () => void;
  onReview: (brief: WritingDirections, draft: WritingDraft) => void;
}) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const continuing = !selected;
  const [draft, setDraft] = useState(initialDraft ?? freshWritingDraft);
  const { preset, limit, brief, intent } = draft;
  // Save the author's own text immediately. Context checkboxes and guides stay opt-in per review.
  const update = (patch: Partial<WritingDraft>) => {
    const next = { ...draft, ...patch };
    setDraft(next);
    onDraft?.(next);
  };
  const [following, setFollowing] = useState(false);
  const [scene, setScene] = useState(false);
  const [writingGuides, setGuides] = useState<WritingDirections['writingGuides']>();
  const words = Number(limit);
  const invalidLimit = continuing && (!Number.isInteger(words) || words < 1 || words > 500);
  const missingStep = !!stepNumber && !brief.trim();
  const workflow = continuing
    ? 'continue'
    : preset === 'dialogue' || preset === 'atmosphere'
      ? 'rewrite'
      : preset;
  const base = direction(continuing ? 'continue' : preset);
  useEffect(() => {
    const node = dialog.current;
    node?.showModal();
    return () => node?.close();
  }, []);
  return (
    <dialog
      ref={dialog}
      className="modal ai-operation-review writing-brief"
      aria-labelledby="writing-heading"
      onKeyDown={(e) => e.stopPropagation()}
      onCancel={onCancel}
    >
      <header className="modal-head">
        <h2 id="writing-heading">{continuing ? 'Continue from cursor' : 'Revise selection'}</h2>
        <span className="sub">{location}</span>
      </header>
      <div className="modal-body">
        {stepNumber && (
          <p>
            Step {stepNumber} · Only these directions are included. Mark progress yourself after
            reviewing the edit.
          </p>
        )}
        {continuing && cursorPosition !== undefined && (
          <p>Insert at character {cursorPosition + 1} in this draft.</p>
        )}
        {initialDraft && (
          <p>Local directions restored. Review this target and choose any context again.</p>
        )}
        {continuing ? (
          <>
            <label className="field">
              Maximum words
              <input
                type="number"
                min={1}
                max={500}
                value={limit}
                onChange={(e) => update({ limit: e.target.value })}
              />
            </label>
            {invalidLimit && <span role="alert">Choose a whole number from 1 to 500.</span>}
            <label>
              <input type="checkbox" checked={scene} onChange={(e) => setScene(e.target.checked)} />{' '}
              Include preceding prose from this scene
            </label>
            <label>
              <input
                type="checkbox"
                disabled={!scene}
                checked={scene && following}
                onChange={(e) => setFollowing(e.target.checked)}
              />{' '}
              Also include following prose
            </label>
          </>
        ) : (
          <>
            <details>
              <summary>Selected passage · {selected.length.toLocaleString()} characters</summary>
              <pre>{selected}</pre>
            </details>
            <label className="field">
              Revision approach
              <select
                value={preset}
                onChange={(e) => update({ preset: e.target.value as keyof typeof presets })}
              >
                {Object.entries(presets).map(([id, label]) => (
                  <option key={id} value={id}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
        <p>{base}</p>
        <label className="field">
          Writing brief
          <textarea
            rows={3}
            value={brief}
            onChange={(e) => update({ brief: e.target.value })}
            placeholder={
              continuing
                ? 'What should happen next?'
                : 'What should change or stay exactly as written?'
            }
          />
        </label>
        <label className="field">
          Scene intent and constraints (optional)
          <textarea
            rows={2}
            value={intent}
            onChange={(e) => update({ intent: e.target.value })}
            placeholder="Add only details you want the model to see."
          />
        </label>
        {missingStep && <p role="alert">Enter directions for this step before review.</p>}
        {guides(writingGuides, setGuides)}
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn" onClick={onCancel}>
          Cancel
        </button>
        <button
          type="button"
          className="btn primary"
          disabled={invalidLimit || missingStep}
          onClick={() =>
            onReview(
              {
                workflow,
                instruction: [
                  base,
                  brief.trim(),
                  intent.trim() && 'Scene intent and constraints\n' + intent.trim(),
                ]
                  .filter(Boolean)
                  .join('\n\n'),
                maxWords: continuing ? words : undefined,
                includeFollowing: continuing && scene && following,
                excerpt: continuing && scene ? 'scene' : 'selection',
                writingGuides,
              },
              draft,
            )
          }
        >
          Review request
        </button>
      </footer>
    </dialog>
  );
}
