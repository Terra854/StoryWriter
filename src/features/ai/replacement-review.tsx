/** Show the exact joined draft, with local-only corrections that always require restaging. */
import { type ComponentRef, useEffect, useRef, useState } from 'react';
import { sourceOffset } from '../editor/scene-boundaries';
import type { InlineSuggestionReviewSuggestion } from './inline-suggestion-review.types';
import { joinedReview, type JoinedReplacement } from './replacement-joins';
import { decisionGroups } from './inline-suggestion-review.decisions';
import { correctionDraft } from './inline-suggestion-review.progress';
import { useSurfaceDraft } from '../workspace/private-drafts';
import './replacement-review.css';

/** Corrections return to the existing review lifecycle, never to the model or editor. */
interface ReviewProps {
  suggestion: InlineSuggestionReviewSuggestion;
  onRevise: (hunkId: string, text: string) => boolean | void;
  onConfirm: (hunkId?: string) => void;
}

/** Keep risky joins visible. Only this explicit acknowledgement accepts flagged text unchanged. */
export function ReplacementReview({ suggestion, onRevise, onConfirm }: ReviewProps) {
  const joins = suggestion[joinedReview];
  if (!joins) return null;
  const flagged = joins.some((join) => join.warnings.length);
  const groups = decisionGroups(suggestion);
  const coupled = new Set(
    groups.filter((group) => group.length > 1).flatMap((group) => group.map((h) => h.id)),
  );
  return (
    <section className="replacement-review" aria-label="Joined text preview">
      {coupled.size > 0 && (
        <p role="note">
          {suggestion.auditIssues?.length
            ? 'These continuity changes rely on the same manuscript evidence. Accept or reject them together.'
            : 'Changes with a shared boundary form a group. Accept or reject each group together.'}
        </p>
      )}
      {joins.map((combined, index) => {
        const join = combined.individual ?? combined;
        const draft = correctionDraft(suggestion, join.id, join.replacement);
        const different =
          join.before !== combined.before ||
          join.after !== combined.after ||
          join.warnings.join('\n') !== combined.warnings.join('\n');
        return (
          <div key={join.id}>
            {joins.length > 1 && (
              <strong>
                Change {index + 1} of {joins.length}
                {coupled.has(join.id) && ' · Grouped'}
              </strong>
            )}
            <p className="joined-passage">
              {join.before}
              <mark>{join.replacement}</mark>
              {join.after}
            </p>
            {join.warnings.length > 0 && <p role="alert">{join.warnings.join(' ')}</p>}
            {different && (
              <>
                <small>If all changes are accepted</small>
                <p className="joined-passage">
                  {combined.before}
                  <mark>{combined.replacement}</mark>
                  {combined.after}
                </p>
                {combined.warnings.length > 0 && <p role="alert">{combined.warnings.join(' ')}</p>}
              </>
            )}
            <div className="ai-staged-edit-actions">
              {join.correction && (
                <button type="button" onClick={() => onRevise(join.id, join.correction!)}>
                  Preview correction
                </button>
              )}
              <EditReplacement
                key={draft.key}
                draft={draft}
                join={join}
                original={suggestion.hunks[index].originalText}
                onRevise={onRevise}
              />
              {!!combined.individual && join.warnings.length > 0 && (
                <button type="button" onClick={() => onConfirm(join.id)}>
                  {coupled.has(join.id)
                    ? 'Accept group as shown'
                    : `Accept change ${index + 1} as shown`}
                </button>
              )}
            </div>
          </div>
        );
      })}
      {flagged && (
        <div className="ai-staged-edit-actions">
          <button type="button" className="primary" onClick={() => onConfirm()}>
            Accept all as shown
          </button>
        </div>
      )}
    </section>
  );
}

/** Textareas normalize every line ending. Preserve unchanged portions of the proposal
 * exactly, including mixed separators, when the writer edits a different word. */
function updateProposal(raw: string, next: string) {
  if (!raw.includes('\r')) return next;
  const previous = raw.replace(/\r\n?/g, '\n');
  let start = 0;
  const limit = Math.min(previous.length, next.length);
  while (start < limit && previous[start] === next[start]) start++;
  let tail = 0;
  while (
    tail < limit - start &&
    previous[previous.length - tail - 1] === next[next.length - tail - 1]
  )
    tail++;
  return (
    raw.slice(0, sourceOffset(raw, start)) +
    next.slice(start, next.length - tail) +
    raw.slice(sourceOffset(raw, previous.length - tail))
  );
}

/** A modal keeps Accept and editor shortcuts separate from an unfinished manual correction. */
function EditReplacement({
  draft,
  join,
  original,
  onRevise,
}: {
  draft: ReturnType<typeof correctionDraft>;
  join: JoinedReplacement;
  original: string;
  onRevise: ReviewProps['onRevise'];
}) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [text, setText] = useState<string | null>(draft.text);
  const editing = text !== null;
  const dirty = editing && text !== join.replacement;
  const markDraft = useSurfaceDraft(dirty, 'AI replacement');
  const [failed, setFailed] = useState(false);
  const close = () => {
    draft.update(null);
    setText(null);
    setFailed(false);
  };
  useEffect(() => {
    if (!editing) return;
    const node = dialog.current;
    if (node?.showModal) node.showModal();
    else node?.setAttribute('open', '');
    return () => node?.close?.();
  }, [editing]);
  return (
    <>
      <button type="button" onClick={() => setText(join.replacement)}>
        Edit replacement
      </button>
      {editing && (
        <dialog
          ref={dialog}
          aria-label="Edit replacement"
          onCancel={(event) => {
            if (dirty) event.preventDefault();
            else close();
          }}
          onInputCapture={markDraft}
          onKeyDown={(event) => event.stopPropagation()}
        >
          <label>
            Replacement text
            <textarea
              value={text}
              onChange={(event) => {
                const next = updateProposal(text, event.target.value);
                draft.update(next);
                setText(next);
                setFailed(false);
              }}
            />
          </label>
          <p className="joined-passage">
            {join.before}
            <mark>{text}</mark>
            {join.after}
          </p>
          {failed && <p role="alert">The target changed. Copy your correction before leaving.</p>}
          <div className="ai-staged-edit-actions">
            <button type="button" onClick={close}>
              {dirty ? 'Discard correction' : 'Cancel'}
            </button>
            <button
              type="button"
              className="primary"
              disabled={!text.trim() || text === original || text === join.replacement}
              onClick={() => {
                if (onRevise(join.id, text) === false) setFailed(true);
                else close();
              }}
            >
              Preview changes
            </button>
          </div>
        </dialog>
      )}
    </>
  );
}
