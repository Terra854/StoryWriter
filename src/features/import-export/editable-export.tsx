/** Review qualified, saved sources before publishing an isolated editable package. */
import { useLayoutEffect, useRef, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import {
  ExchangeDialog,
  ExchangeList,
  ExchangeNotices,
  type PublishingDialogProps,
} from './project-content';
import { useExchangeJob } from './project-content.api';
import { exchangeCount, exportProjectContentStatus } from './project-content.store';
import type { ExportedProjectFile, ExportProjectContentResult } from './project-content.types';

/** The backend validates each qualified owner and reserves a new child of the selected parent. */
interface Selection {
  project_path: string;
  project_id: string;
  parent: string;
  name: string;
  chapters: { story_id: string; id: string }[];
  include_world_entries: boolean;
  world_entry_ids: string[];
}

/** Display the actual output inventory in its reviewed order. */
interface Inventory {
  token: string;
  files: (ExportedProjectFile & {
    story_id: string | null;
    summary: string | null;
    order: number;
  })[];
  warnings: string[];
  target_path: string;
}

/** Recheck draft ownership after any asynchronous review or save. */
interface Approval {
  selection: Selection;
  inventory: Inventory;
  stamp: string;
}

/** A tuple keeps two stories with the same local chapter ID distinct. */
function chapterKey(storyId: string, id: string) {
  return JSON.stringify([storyId, id]);
}

/** Change the checked state of a single row or an entire visible story. */
function toggle(set: Set<string>, keys: string[], checked: boolean) {
  const next = new Set(set);
  for (const key of keys)
    if (checked) next.delete(key);
    else next.add(key);
  return next;
}

/** Interrupted staging directories never supply importable finished packages. */
interface AbandonedExport {
  path: string;
  files: number;
  bytes: number;
  token: string | null;
}

/** The editable export may include world notes only after the author explicitly opts in. */
export function ProjectContentExportDialog({
  workspace,
  projectPath,
  tabs,
  onSaveAll,
  onClose,
}: PublishingDialogProps) {
  const job = useExchangeJob();
  const [folder, setFolder] = useState('');
  const [abandoned, setAbandoned] = useState<{ parent: string; rows: AbandonedExport[] } | null>(
    null,
  );
  const [confirm, setConfirm] = useState<string | null>(null);
  /** A changed parent invalidates the review. Native cleanup repeats the inventory checks. */
  function inspectExports(remove: string | null = null) {
    const parent = folder.trim();
    setConfirm(null);
    setAbandoned(null);
    void job.start(
      remove ? 'Removing reviewed temporary files…' : 'Checking interrupted exports…',
      (invoke) => invoke<AbandonedExport[]>('interrupted_exports', { parent, remove }),
      (rows) => setAbandoned({ parent, rows }),
      remove ? 'apply' : 'review',
    );
  }
  const [name, setName] = useState('Editable copy');
  const [manuscripts, setManuscripts] = useState(true);
  const [world, setWorld] = useState(false);
  const [excluded, setExcluded] = useState(new Set<string>());
  const [savedConsent, setSavedConsent] = useState('');
  const [approval, setApproval] = useState<Approval | null>(null);
  const [result, setResult] = useState<ExportProjectContentResult | null>(null);
  const entries = workspace.world_entries ?? [];
  const chapters = workspace.documents.filter(
    (doc) => manuscripts && !excluded.has(chapterKey(doc.story_id, doc.id)),
  );
  const notes = entries.filter((entry) => world && !excluded.has(entry.id));
  const selectedChapters = new Set(chapters.map((doc) => chapterKey(doc.story_id, doc.id)));
  const selectedNotes = new Set(notes.map((entry) => entry.id));
  const selectedTabs = tabs.filter((tab) =>
    tab.kind === 'worldEntry'
      ? selectedNotes.has(tab.entryId ?? '')
      : selectedChapters.has(chapterKey(tab.storyId ?? '', tab.documentId ?? '')),
  );
  const dirty = selectedTabs.filter((t) => t.dirty);
  const saving = selectedTabs.some((t) => t.saving);
  const selection: Selection = {
    project_path: projectPath,
    project_id: workspace.project_id,
    parent: folder.trim(),
    name,
    chapters: chapters.map(({ story_id, id }) => ({ story_id, id })),
    world_entry_ids: notes.map((entry) => entry.id),
    include_world_entries: world,
  };
  const scope = JSON.stringify(selection);
  const stamp = JSON.stringify([
    scope,
    selectedTabs.map((t) => [t.id, t.generation, t.diskVersion, t.dirty, t.saving]),
  ]);
  const current = useRef({ stamp, scope, dirty: dirty.length, saving });
  useLayoutEffect(() => {
    current.current = { stamp, scope, dirty: dirty.length, saving };
  });
  const valid =
    !!selection.parent &&
    !!name.trim() &&
    name.trim() === name &&
    !/[\\/:*?"<>|]/.test(name) &&
    chapters.length + notes.length > 0 &&
    (!world || notes.length > 0) &&
    !saving;
  const ready = approval?.stamp === stamp ? approval : null;
  const inventory = ready?.inventory;
  const canReview = valid && (!dirty.length || savedConsent === stamp);
  const stale = approval !== null && !ready;
  const status = result
    ? exportProjectContentStatus(result)
    : stale
      ? 'Draft or selection changed. Review again.'
      : inventory
        ? `Review ${exchangeCount(inventory.files.length, 'file')} before exporting.`
        : `${exchangeCount(chapters.length, 'chapter')} · ${exchangeCount(notes.length, 'world entry', 'world entries')}`;
  const step = inventory ? 'Review' : 'Choose files';

  /** Selection edits revoke the prior decision even if the new selection later changes back. */
  function reset() {
    setConfirm(null);
    setAbandoned(null);
    setSavedConsent('');
    setResult(null);
    setApproval(null);
    job.clear();
  }

  /** Save All owns checkpointing and conflict checks for both manuscripts and world tabs. */
  function review(save: boolean) {
    if (!valid || (!save && !canReview)) return;
    setResult(null);
    setApproval(null);
    void job.start(
      save ? 'Saving all drafts…' : 'Reviewing saved files…',
      async (invoke) => {
        if (save) {
          if (!(await onSaveAll()))
            throw Error('Could not save all drafts. Close this dialog to review Save All results.');
          // React must commit the acknowledged tab versions before we bind this review to them.
          await new Promise((resolve) => setTimeout(resolve, 0));
          if (current.current.scope !== scope || current.current.dirty || current.current.saving)
            throw Error('The selection changed while saving. Review your drafts and retry.');
        }
        const approvedStamp = save ? current.current.stamp : stamp;
        const inventory = await invoke<Inventory>('review_editable_export', selection);
        return { selection, inventory, stamp: approvedStamp };
      },
      setApproval,
    );
  }

  /** A failed publication always requires another review of the target and source files. */
  function publish() {
    if (!ready || !canReview) return;
    const request = { selection: ready.selection, token: ready.inventory.token };
    setApproval(null);
    void job.start(
      'Exporting editable files…',
      (invoke) => invoke<ExportProjectContentResult>('apply_editable_export', request),
      (response) => {
        setSavedConsent('');
        setResult(response);
      },
      'apply',
    );
  }

  return (
    <ExchangeDialog
      title="Export Project Content"
      step={step}
      job={job}
      status={status}
      onClose={onClose}
      actions={
        inventory ? (
          <>
            <button type="button" className="btn-ghost" onClick={reset}>
              Back
            </button>
            <button type="button" className="btn-primary" disabled={!canReview} onClick={publish}>
              Export content
            </button>
          </>
        ) : (
          <button
            type="button"
            className="btn-primary"
            disabled={!canReview}
            onClick={() => review(false)}
          >
            Review export
          </button>
        )
      }
    >
      {inventory ? (
        <>
          <div className="import-export-card">
            <strong>New folder</strong>
            <span>{inventory.target_path}</span>
            {world && (
              <p className="exchange-warning">Includes private world notes and summaries.</p>
            )}
            {dirty.length > 0 && (
              <p>Using saved versions. Changes in open drafts will stay in the editor.</p>
            )}
            <ExchangeList
              items={inventory.warnings}
              label="Warnings"
              render={(warning, i) => (
                <p key={i} className="exchange-warning">
                  {warning}
                </p>
              )}
            />
          </div>
          <ExchangeList
            items={inventory.files}
            label="Files"
            render={(file, i) => (
              <div className="exchange-file" key={file.path}>
                <strong>
                  {i + 1}. {file.title}
                </strong>
                <span>{file.path}</span>
                {file.summary && <p>{file.summary}</p>}
              </div>
            )}
          />
        </>
      ) : (
        <>
          <section className="import-export-card">
            <p>
              Export editable Markdown in a new folder. Use Back up or restore to keep full project
              history.
            </p>
            {folder.trim() && (
              <div className="import-export-card">
                <button
                  type="button"
                  className="btn-ghost"
                  disabled={job.busy}
                  onClick={() => inspectExports()}
                >
                  Review interrupted exports
                </button>
                {abandoned?.parent === folder.trim() &&
                  (!abandoned.rows.length ? (
                    <p>No inactive registered copies found here.</p>
                  ) : (
                    abandoned.rows.map((row) => (
                      <div key={row.path}>
                        <strong>{row.path}</strong>
                        {row.token ? (
                          <>
                            <p>
                              {row.files} temporary files · {row.bytes.toLocaleString()} bytes. May
                              contain private text.
                            </p>
                            {confirm === row.token ? (
                              <>
                                <p>
                                  Permanently delete these temporary files? This cannot be undone.
                                </p>
                                <button
                                  type="button"
                                  className="btn-ghost"
                                  onClick={() => setConfirm(null)}
                                >
                                  Keep files
                                </button>
                                <button
                                  type="button"
                                  className="btn-primary"
                                  onClick={() => inspectExports(row.token)}
                                >
                                  Delete temporary files
                                </button>
                              </>
                            ) : (
                              <button
                                type="button"
                                className="btn-ghost"
                                onClick={() => setConfirm(row.token)}
                              >
                                Review removal
                              </button>
                            )}
                          </>
                        ) : (
                          <p>Contents or identity could not be verified. Inspect manually.</p>
                        )}
                      </div>
                    ))
                  ))}
              </div>
            )}
            <div className="exchange-line">
              <label className="import-export-field">
                <span>Export folder</span>
                <input
                  className="set-text"
                  value={folder}
                  placeholder="Choose an existing parent folder"
                  onChange={(event) => {
                    reset();
                    setFolder(event.target.value);
                  }}
                />
              </label>
              <button
                type="button"
                className="btn-ghost"
                onClick={() =>
                  void job.start(
                    'Choosing folder…',
                    () => open({ directory: true, multiple: false }),
                    (path) => {
                      if (path) {
                        reset();
                        setFolder(path);
                      }
                    },
                    'local',
                  )
                }
              >
                Choose folder
              </button>
            </div>
            <label className="import-export-field">
              <span>New folder name</span>
              <input
                className="set-text"
                value={name}
                onChange={(event) => {
                  reset();
                  setName(event.target.value);
                }}
              />
            </label>
          </section>
          <section className="import-export-card">
            <div className="import-export-options">
              <label>
                <input
                  type="checkbox"
                  checked={manuscripts}
                  onChange={(event) => {
                    reset();
                    setManuscripts(event.target.checked);
                  }}
                />
                Manuscripts
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={world}
                  disabled={!entries.length}
                  onChange={(event) => {
                    reset();
                    setWorld(event.target.checked);
                  }}
                />
                World entries
              </label>
            </div>
            {world && (
              <p className="exchange-warning">
                Selected world notes and summaries will be included. Check for private material
                before sharing.
              </p>
            )}
            {saving && <p>Waiting for a save to finish…</p>}
            {dirty.length > 0 && (
              <section className="exchange-drafts">
                <strong>Unsaved changes · {dirty.length}</strong>
                <ExchangeList
                  label="Drafts"
                  items={dirty}
                  pageSize={5}
                  render={(tab) => <span key={tab.id}>{tab.title}</span>}
                />
                <label>
                  <input
                    type="checkbox"
                    checked={savedConsent === stamp}
                    onChange={(event) => setSavedConsent(event.target.checked ? stamp : '')}
                  />
                  Use saved versions and leave drafts open
                </label>
                <button
                  type="button"
                  className="btn-ghost"
                  disabled={!valid}
                  onClick={() => review(true)}
                >
                  Save all and review
                </button>
              </section>
            )}
            {manuscripts && !workspace.documents.length && <p>No manuscript chapters yet.</p>}
            {manuscripts &&
              workspace.stories.map((story) => {
                const docs = workspace.documents.filter((d) => d.story_id === story.id);
                if (!docs.length) return null;
                const keys = docs.map((d) => chapterKey(story.id, d.id));
                const count = keys.filter((key) => !excluded.has(key)).length;
                return (
                  <section key={story.id} className="exchange-group">
                    <header>
                      <strong>
                        {story.name} · {count} / {docs.length}
                      </strong>
                      <button
                        type="button"
                        className="btn-ghost"
                        onClick={() => {
                          reset();
                          setExcluded(toggle(excluded, keys, count !== docs.length));
                        }}
                      >
                        {count === docs.length ? 'Clear story' : 'Select story'}
                      </button>
                    </header>
                    <ExchangeList
                      items={docs}
                      label={story.name}
                      render={(doc, i) => (
                        <label key={doc.id}>
                          <input
                            type="checkbox"
                            checked={!excluded.has(keys[i])}
                            onChange={(event) => {
                              reset();
                              setExcluded(toggle(excluded, [keys[i]], event.target.checked));
                            }}
                          />
                          {doc.title}
                        </label>
                      )}
                    />
                  </section>
                );
              })}
            {world && (
              <ExchangeList
                items={entries}
                label="World entries"
                render={(entry) => (
                  <label key={entry.id}>
                    <input
                      type="checkbox"
                      checked={!excluded.has(entry.id)}
                      onChange={(event) => {
                        reset();
                        setExcluded(toggle(excluded, [entry.id], event.target.checked));
                      }}
                    />
                    {entry.name}
                  </label>
                )}
              />
            )}
          </section>
          {result && <ExchangeNotices notices={result.skipped} />}
        </>
      )}
    </ExchangeDialog>
  );
}
