/** Compare saved story checkpoints and hand one verified prose change to the existing editor. */
import { type ComponentRef, useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import {
  captureMilestone,
  compareMilestones,
  inspectMilestone,
  listMilestones,
  milestoneOwner,
  type ChapterChange,
  type Comparison,
  type Inspection,
  type MilestoneSummary,
} from './milestone-api';
import {
  canStageMilestone,
  milestoneSuggestion,
  verifyMilestoneRestore,
  type MilestoneSuggestion,
} from './milestone-restore';
import './milestones.css';

/** The shell owns tab identity, pending proposals and final acceptance. */
interface Props {
  workspace: ProjectWorkspace;
  tabs: OpenDocumentTab[];
  activeTab: OpenDocumentTab | null;
  onClose: () => void;
  onStage: (suggestion: MilestoneSuggestion, expectedTab: OpenDocumentTab) => boolean;
}

/** A project or story switch destroys the old review, including all in-flight actions. */
export function ManuscriptMilestones(props: Props) {
  const { workspace, activeTab } = props;
  const storyId = activeTab?.storyId ?? workspace.active_story_id ?? '';
  return (
    <StoryDialog
      {...props}
      storyId={storyId}
      key={JSON.stringify([
        workspace.project_id,
        workspace.root_path,
        workspace.resolved_root,
        storyId,
      ])}
    />
  );
}

/** Show independent changes together instead of hiding a rename behind a text edit. */
function changeLabel(row: ChapterChange) {
  if (row.change === 'added') return 'Added';
  if (row.change === 'removed') return 'Removed';
  if (row.change === 'unchanged') return 'Unchanged';
  return [
    row.renamed && 'Renamed from “' + row.old_title + '”',
    row.reordered && 'Reordered ' + row.old_position + ' → ' + row.position,
    row.text_changed && 'Text changed',
  ]
    .filter(Boolean)
    .join(' · ');
}

/** Names need not be unique. The selected UUID always identifies the underlying checkpoint. */
function milestoneLabel(item: MilestoneSummary) {
  return (
    item.name +
    ' · ' +
    new Date(item.created_at).toLocaleString() +
    ' · ' +
    item.chapter_count +
    (item.chapter_count === 1 ? ' chapter · ' : ' chapters · ') +
    item.word_count.toLocaleString() +
    (item.word_count === 1 ? ' word' : ' words')
  );
}

/** The diff is only for reading. Restoration always uses the full, original string. */
function ChapterDiff({ inspection }: { inspection: Inspection }) {
  const { before, after, diff } = inspection;
  return (
    <section className="milestone-inspection" aria-label="Chapter comparison">
      <h3>{before?.title ?? after?.title}</h3>
      {inspection.diff_omitted ? (
        <p role="status">
          The two versions exceed 2 MiB or 50,000 lines combined. Open the full texts below to
          compare them without line highlighting.
        </p>
      ) : diff ? (
        <>
          <p>− From the milestone &nbsp; + From the comparison version</p>
          <pre tabIndex={0} aria-label="Text changes">
            {diff}
          </pre>
        </>
      ) : (
        <p>{before && after ? 'Chapter text is identical.' : 'This chapter is empty.'}</p>
      )}
      {[before, after].map(
        (chapter, index) =>
          chapter && (
            <details key={index}>
              <summary>
                {index === 0 ? 'Milestone text' : 'Comparison text'} · {chapter.title}
              </summary>
              <pre tabIndex={0}>{chapter.content || '(Empty chapter)'}</pre>
            </details>
          ),
      )}
    </section>
  );
}

/** Keep review controls scoped to one story while still observing live tab edits. */
function StoryDialog({
  workspace,
  activeTab,
  tabs,
  storyId,
  onClose,
  onStage,
}: Props & { storyId: string }) {
  const [owner] = useState(() => milestoneOwner(workspace, storyId));
  const [milestones, setMilestones] = useState<MilestoneSummary[]>([]);
  const [damaged, setDamaged] = useState(0);
  const [oversized, setOversized] = useState(0);
  const [next, setNext] = useState<string | null>(null);
  const [name, setName] = useState('');
  const [fromId, setFromId] = useState('');
  const [toId, setToId] = useState('');
  const [comparison, setComparison] = useState<Comparison>();
  const [inspection, setInspection] = useState<Inspection>();
  // Identical bytes after undo or a reload still require another author inspection.
  const [inspectedTab, setInspectedTab] = useState<OpenDocumentTab | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState('');
  const [message, setMessage] = useState('');
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const currentTab = useRef(activeTab);
  const mounted = useRef(false);
  const selected = milestones.find((item) => item.id === fromId);
  const unsaved = tabs.filter((tab) => tab.storyId === storyId && (tab.dirty || tab.saving));
  const storyName = workspace.stories.find((story) => story.id === storyId)?.name;
  const sameGeneration =
    inspectedTab &&
    activeTab &&
    inspectedTab.id === activeTab.id &&
    inspectedTab.generation === activeTab.generation &&
    inspectedTab.undoLifetime === activeTab.undoLifetime &&
    inspectedTab.reloadEpoch === activeTab.reloadEpoch;
  const validOwner = Boolean(owner.project_id && owner.resolved_root && storyName);
  useLayoutEffect(() => {
    currentTab.current = activeTab;
  }, [activeTab]);
  useLayoutEffect(() => {
    const node = dialog.current!;
    const previous = document.activeElement;
    mounted.current = true;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => {
      mounted.current = false;
      node.close?.();
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  useEffect(() => {
    if (!validOwner) return;
    let active = true;
    void listMilestones(owner)
      .then((result) => {
        if (!active) return;
        setMilestones(result.milestones);
        setDamaged(result.damaged);
        setOversized(result.oversized ?? 0);
        setNext(result.next ?? null);
        setFromId(result.milestones[0]?.id ?? '');
      })
      .catch((reason) => {
        if (active) setError(String(reason));
      })
      .finally(() => {
        if (active) setBusy(false);
      });
    return () => {
      active = false;
    };
  }, [owner, validOwner]);

  /** A changed endpoint invalidates all chapter choices and their previous comparison token. */
  function reset() {
    setComparison(undefined);
    setInspection(undefined);
    setError('');
    setMessage('');
  }

  /** Serialize local commands and retire a stale preview if its source disappears. */
  async function perform(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);
    setError('');
    setMessage('');
    try {
      await action();
    } catch (reason) {
      setInspection(undefined);
      setError(String(reason));
    } finally {
      if (mounted.current) setBusy(false);
    }
  }

  /** Capture only the native saved inventory, including when an unsaved tab is visible. */
  async function capture() {
    const item = await captureMilestone(owner, name.trim());
    reset();
    setMilestones((rows) => [item, ...rows]);
    setName('');
    setFromId(item.id);
    setToId('');
    setMessage('Captured “' + item.name + '” from saved chapters.');
  }

  /** A batch may contain only other stories. Keep its continuation available in that case. */
  async function loadMore() {
    if (!next) return;
    const result = await listMilestones(owner, next);
    setMilestones((rows) => {
      const known = new Set(rows.map((item) => item.id));
      return [...rows, ...result.milestones.filter((item) => !known.has(item.id))].sort((a, b) =>
        b.created_at.localeCompare(a.created_at),
      );
    });
    if (!fromId) setFromId(result.milestones[0]?.id ?? '');
    setDamaged((count) => count + result.damaged);
    setOversized(result.oversized ?? 0);
    setNext(result.next ?? null);
  }

  /** A new compare is always allowed, including after the saved story changed outside the app. */
  async function compare() {
    reset();
    setComparison(await compareMilestones(owner, fromId, toId || null));
  }

  /** Recheck after the asynchronous read and let the shell guard the final acceptance too. */
  async function stage() {
    if (!selected || !inspection || !activeTab || toId || !sameGeneration) return;
    const suggestion = milestoneSuggestion(owner, selected, inspection, activeTab);
    if (
      !suggestion ||
      !(await verifyMilestoneRestore(suggestion, workspace, activeTab)) ||
      currentTab.current !== activeTab ||
      !mounted.current ||
      !onStage(suggestion, activeTab)
    ) {
      throw new Error(
        'The draft, saved chapter or review changed. Compare again before restoring.',
      );
    }
    onClose();
  }

  return (
    <dialog
      className="modal manuscript-milestones"
      ref={dialog}
      aria-labelledby="milestone-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
    >
      <header className="modal-head">
        <div>
          <h2 id="milestone-title">Manuscript milestones</h2>
          <span className="sub">{storyName}</span>
        </div>
        <button type="button" className="modal-x" aria-label="Close milestones" onClick={onClose}>
          ×
        </button>
      </header>
      <div className="modal-body">
        {!validOwner ? (
          <p role="alert">Open a saved manuscript story to review milestones.</p>
        ) : (
          <>
            <p>
              A milestone keeps the saved chapter text, titles and order for this story. Unsaved
              drafts, notes and worldbuilding are excluded.
            </p>
            <details>
              <summary>Milestone limits</summary>
              <p>
                Up to 10,000 chapters and 32 MiB of chapter text and metadata per story. Each
                chapter can contain 4 MiB of text, with 1 MiB per metadata file. The encoded
                milestone must fit in 64 MiB. History loads in batches of up to 128 files or 64 MiB.
                Manuscript and milestone folders support up to 32,768 entries each.
              </p>
            </details>
            {unsaved.length > 0 && (
              <p className="milestone-warning" role="status">
                Unsaved or saving chapters · {unsaved.map((tab) => tab.title).join(', ')}. Save
                first to include the latest changes.
              </p>
            )}
            <form
              className="milestone-controls"
              onSubmit={(event) => {
                event.preventDefault();
                if (name.trim()) void perform(capture);
              }}
            >
              <label>
                Milestone name
                <input
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  disabled={busy}
                  maxLength={120}
                />
              </label>
              <button type="submit" className="btn-primary" disabled={busy || !name.trim()}>
                Capture saved story
              </button>
            </form>
            {damaged > 0 && (
              <p role="alert">
                {damaged} unreadable milestone {damaged === 1 ? 'file was' : 'files were'} preserved
                and excluded.
              </p>
            )}
            {oversized > 0 && (
              <p role="alert">
                {oversized} {oversized === 1 ? 'file exceeds' : 'files exceed'} the 64 MiB milestone
                limit. The original files remain on disk.
              </p>
            )}
            {next && (
              <button className="btn" disabled={busy} onClick={() => void perform(loadMore)}>
                Load more milestones
              </button>
            )}
            {!!milestones.length && (
              <div className="milestone-controls">
                <label>
                  From milestone
                  <select
                    value={fromId}
                    disabled={busy}
                    onChange={(event) => {
                      reset();
                      setFromId(event.target.value);
                      if (event.target.value === toId) setToId('');
                    }}
                  >
                    {milestones.map((item) => (
                      <option key={item.id} value={item.id}>
                        {milestoneLabel(item)}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  Compare with
                  <select
                    value={toId}
                    disabled={busy}
                    onChange={(event) => {
                      reset();
                      setToId(event.target.value);
                    }}
                  >
                    <option value="">Current saved story</option>
                    {milestones
                      .filter((item) => item.id !== fromId)
                      .map((item) => (
                        <option key={item.id} value={item.id}>
                          {milestoneLabel(item)}
                        </option>
                      ))}
                  </select>
                </label>
                <button
                  className="btn"
                  disabled={busy || !selected}
                  onClick={() => void perform(compare)}
                >
                  Compare
                </button>
              </div>
            )}
            {!milestones.length && !next && !busy && !error && (
              <p>No milestones yet for this story.</p>
            )}
            {message && <p role="status">{message}</p>}
            {error && <p role="alert">{error}</p>}
            {busy && <p role="status">Checking saved files…</p>}
            {comparison && (
              <section aria-label="Chapter changes">
                <h3>
                  {comparison.chapters.filter((row) => row.change !== 'unchanged').length} of{' '}
                  {comparison.chapters.length} chapters changed
                </h3>
                <div className="milestone-chapters">
                  {comparison.chapters.map((row) => (
                    <button
                      type="button"
                      key={row.id}
                      disabled={busy}
                      aria-pressed={(inspection?.before ?? inspection?.after)?.id === row.id}
                      onClick={() =>
                        void perform(async () => {
                          setInspection(undefined);
                          const read = await inspectMilestone(
                            owner,
                            fromId,
                            toId || null,
                            comparison.token,
                            row.id,
                          );
                          if (
                            read.token !== comparison.token ||
                            (read.before ?? read.after)?.id !== row.id
                          )
                            throw new Error('Chapter comparison changed. Compare again.');
                          setInspectedTab(activeTab);
                          setInspection(read);
                        })
                      }
                    >
                      <span>
                        {row.position ?? '—'} · {row.title}
                      </span>
                      <small>{changeLabel(row)}</small>
                    </button>
                  ))}
                </div>
              </section>
            )}
            {inspection && (
              <>
                <ChapterDiff inspection={inspection} />
                <p>
                  Restore stages only this chapter’s text for review. Its current title, position
                  and metadata stay in place.
                </p>
                {!toId && sameGeneration && canStageMilestone(storyId, activeTab, inspection) ? (
                  <div>
                    <button
                      className="btn-primary"
                      disabled={busy}
                      onClick={() => void perform(stage)}
                    >
                      Stage chapter restore
                    </button>
                  </div>
                ) : (
                  <p>
                    {toId
                      ? 'Compare with the current saved story to stage a restore.'
                      : 'To restore changed text, open the matching chapter and resolve unsaved or external changes first. Added and removed chapters are view-only.'}
                  </p>
                )}
              </>
            )}
          </>
        )}
      </div>
    </dialog>
  );
}
