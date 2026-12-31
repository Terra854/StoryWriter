/** Reviewed world identity changes are independent of the notes tab and fact authority. */
import { useEffect, useLayoutEffect, useRef, useState, type ComponentRef } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import { useDraftSession, useSurfaceDraft } from '../workspace/private-drafts';
import type { ProjectWorkspace, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import { readWorldTab } from './edit-world-entries.api';
import type { WorldEntryDetails, WorldTabSnapshot } from './edit-world-entries.types';
import './world-metadata.css';

interface Props {
  workspace: ProjectWorkspace;
  entryId: string;
  tabVersion?: string | null;
  blocked: boolean;
  onClose: () => void;
  onSaved: (record: WorldEntryDetails, expectedVersion: string) => void;
}

type Fields = Pick<WorkspaceWorldEntry, 'category_id' | 'name' | 'aliases' | 'summary' | 'status'>;
type Review = {
  state: 'review';
  collisions: { entry_id: string; name: string; label: string }[];
  token: string;
};
type Result = Review | { state: 'saved'; record: WorldEntryDetails };

/** Keep an exact original, including multiline aliases and legacy authority labels. */
function fields(entry: WorkspaceWorldEntry): Fields {
  const { category_id, name, aliases, summary, status } = entry;
  return { category_id, name, aliases: [...aliases], summary, status };
}

/** Compare Unicode scalars as the native matcher does, without conflating punctuation. */
function labelKey(value: string) {
  return Array.from(value.trim(), (letter) => letter.toLowerCase()).join('');
}

/** A captured category cannot silently follow a replacement with the same ID. */
function reviewedCategories(workspace: ProjectWorkspace) {
  const rows = workspace.world_categories ?? [];
  const counts = new Map<string, number>();
  for (const row of rows) counts.set(row.id, (counts.get(row.id) ?? 0) + 1);
  return rows.filter(
    (row) => row.project_id === workspace.project_id && !!row.id.trim() && counts.get(row.id) === 1,
  );
}

/** The shell keys this dialog by owner and target. Keep the original version stable until
 * the author discards the draft or a guarded save succeeds. */
export function WorldMetadataDialog({
  workspace,
  entryId,
  tabVersion,
  blocked,
  onClose,
  onSaved,
}: Props) {
  const { root_path: root, project_id: project, resolved_root: resolved } = workspace;
  const [categories] = useState(() => reviewedCategories(workspace));
  const [base, setBase] = useState<WorldTabSnapshot | null>(null);
  const [draft, setDraft] = useState<Fields | null>(null);
  const [keepName, setKeepName] = useState(false);
  const [error, setError] = useState(
    resolved ? '' : 'Reopen this project to verify the entry location.',
  );
  const [review, setReview] = useState<Review | null>(null);
  const [discard, setDiscard] = useState(false);
  const [busy, setBusy] = useState(false);
  const session = useDraftSession();
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const nameField = useRef<ComponentRef<'input'>>(null);
  const keepEditing = useRef<ComponentRef<'button'>>(null);
  const warning = useRef<ComponentRef<'div'>>(null);
  const changed = !!base && !!draft && JSON.stringify(draft) !== JSON.stringify(fields(base.entry));
  const markDraft = useSurfaceDraft(changed, 'World entry details');
  const stale = !!base && tabVersion != null && tabVersion !== base.disk_version;

  useLayoutEffect(() => {
    const element = dialog.current!;
    if (element.showModal) element.showModal();
    else element.setAttribute('open', '');
    return () => element.close?.();
  }, []);
  useLayoutEffect(() => {
    if (discard) keepEditing.current?.focus();
    else if (base) nameField.current?.focus();
  }, [base, discard]);
  useLayoutEffect(() => {
    if (error || review) warning.current?.focus();
  }, [review, error]);
  useEffect(() => {
    if (!resolved) return;
    let cancelled = false;
    void readWorldTab(root, entryId, project, resolved)
      .then((record) => {
        if (cancelled) return;
        if (
          record.entry.id !== entryId ||
          record.entry.project_id !== project ||
          !record.disk_version
        ) {
          throw Error('The entry owner changed. Reopen this project.');
        }
        setBase(record);
        setDraft(fields(record.entry));
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(String(reason));
      });
    return () => {
      cancelled = true;
    };
  }, [root, project, resolved, entryId]);

  /** Keep the warning tied only to the exact fields originally sent for review. */
  const patch = (next: Partial<Fields>) => {
    if (!draft || busy) return;
    setError('');
    setReview(null);
    setDraft({ ...draft, ...next });
  };
  const close = () => {
    if (busy) return;
    if (discard) setDiscard(false);
    else if (changed) setDiscard(true);
    else onClose();
  };
  const category = categories.find((row) => row.id === draft?.category_id);
  const oldLabel = base?.entry.name ?? '';
  const canKeep =
    !!draft &&
    !!oldLabel.trim() &&
    labelKey(draft.name) !== labelKey(oldLabel) &&
    !draft.aliases.some((alias) => labelKey(alias) === labelKey(oldLabel));
  const disabled = busy || blocked || stale;
  /** A warning is a read-only response. A submitted confirmation is rechecked on disk. */
  const save = async () => {
    if (!base || !draft || !category || disabled || !changed || !resolved) return;
    const finish = session.beginWrite();
    setBusy(true);
    setError('');
    try {
      const result = await invokeCommand<Result>('save_world_metadata', {
        request: {
          project_path: root,
          project_id: project,
          resolved_root: resolved,
          entry_id: entryId,
          expected_disk_version: base.disk_version,
          category,
          name: draft.name,
          status: draft.status,
          summary: draft.summary,
          aliases: keepName && canKeep ? [...draft.aliases, oldLabel] : draft.aliases,
          collision_review: review?.token ?? null,
        },
      });
      if (result.state === 'review') {
        setReview(result);
        return;
      }
      const saved = result.record;
      if (
        saved.entry.id !== entryId ||
        saved.entry.project_id !== project ||
        saved.workspace.project_id !== project ||
        saved.workspace.resolved_root !== resolved ||
        saved.workspace.root_path !== root ||
        !saved.disk_version
      ) {
        throw Error('The saved entry could not be verified. Refresh the project.');
      }
      onSaved(saved, base.disk_version);
      onClose();
    } catch (reason: unknown) {
      setReview(null);
      setError(String(reason));
    } finally {
      finish();
      setBusy(false);
    }
  };

  return (
    <dialog
      ref={dialog}
      className="modal world-metadata"
      aria-labelledby="world-metadata-title"
      onCancel={(event) => {
        event.preventDefault();
        close();
      }}
    >
      <header className="modal-head">
        <h2 id="world-metadata-title">Edit world entry details</h2>
        <button
          type="button"
          aria-label="Close entry details"
          className="modal-x"
          disabled={busy}
          onClick={close}
        >
          ×
        </button>
      </header>
      {discard ? (
        <div className="modal-body">
          <p>Discard unsaved entry details?</p>
          <button
            ref={keepEditing}
            type="button"
            className="btn-ghost"
            onClick={() => setDiscard(false)}
          >
            Keep editing
          </button>
          <button type="button" className="btn-danger" onClick={onClose}>
            Discard changes
          </button>
        </div>
      ) : (
        <>
          <div className="modal-body" onInputCapture={markDraft} onClickCapture={markDraft}>
            <p>
              Rename here to check for shared names and aliases. Editing the notes title skips that
              check. Notes, pins and facts stay unchanged.
            </p>
            {blocked && (
              <p role="alert">
                Save or discard the open notes draft before changing entry details.
              </p>
            )}
            {stale && (
              <p role="alert">
                The notes tab and saved entry differ. Reopen the entry before saving details.
              </p>
            )}
            {!draft && !error && <p role="status">Loading entry details…</p>}
            {draft && (
              <>
                <label className="field">
                  Entry name
                  <input
                    ref={nameField}
                    disabled={disabled}
                    value={draft.name}
                    onChange={(event) => patch({ name: event.target.value })}
                  />
                </label>
                {canKeep && (
                  <label>
                    <input
                      type="checkbox"
                      checked={keepName}
                      disabled={disabled}
                      onChange={(event) => {
                        setKeepName(event.target.checked);
                        setReview(null);
                      }}
                    />{' '}
                    Keep “{oldLabel}” as an alias
                  </label>
                )}
                <div className="row-2">
                  <label className="field">
                    Category
                    <select
                      value={category?.id ?? ''}
                      disabled={disabled}
                      onChange={(event) => patch({ category_id: event.target.value })}
                    >
                      {!category && <option value="">Select an available category</option>}
                      {categories.map((row) => (
                        <option key={row.id} value={row.id}>
                          {row.name}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    Entry status
                    <select
                      value={draft.status}
                      disabled={disabled}
                      onChange={(event) => patch({ status: event.target.value })}
                    >
                      {!['draft', 'proposed', 'canon'].includes(draft.status) && (
                        <option value={draft.status}>
                          {draft.status || 'Unspecified'} (existing)
                        </option>
                      )}
                      <option value="draft">Draft</option>
                      <option value="proposed">Proposed</option>
                      <option value="canon">Canon</option>
                    </select>
                  </label>
                </div>
                {!category && (
                  <p role="alert">
                    Choose a unique category in this project. Repair missing or duplicate categories
                    in Manage categories.
                  </p>
                )}
                <label className="field">
                  Summary
                  <textarea
                    rows={3}
                    disabled={disabled}
                    value={draft.summary}
                    onChange={(event) => patch({ summary: event.target.value })}
                  />
                </label>
                <div role="group" aria-label="Aliases">
                  <h3>Aliases</h3>
                  {draft.aliases.map((alias, index) => (
                    <div className="world-alias field" key={index}>
                      <textarea
                        aria-label={`Alias ${index + 1}`}
                        rows={2}
                        disabled={disabled}
                        value={alias}
                        onChange={(event) =>
                          patch({
                            aliases: draft.aliases.map((item, i) =>
                              i === index ? event.target.value : item,
                            ),
                          })
                        }
                      />
                      <button
                        className="btn-ghost"
                        type="button"
                        aria-label={`Remove alias ${index + 1}`}
                        disabled={disabled}
                        onClick={() =>
                          patch({ aliases: draft.aliases.filter((_, i) => i !== index) })
                        }
                      >
                        Remove
                      </button>
                    </div>
                  ))}
                  <button
                    type="button"
                    className="btn-ghost"
                    disabled={disabled}
                    onClick={() => patch({ aliases: [...draft.aliases, ''] })}
                  >
                    Add alias
                  </button>
                </div>
              </>
            )}
            {(review || error) && (
              <div ref={warning} tabIndex={-1} role="alert">
                {error}
                {review && (
                  <>
                    <strong>Shared names and aliases</strong>
                    <p>
                      Automatic mentions may be ambiguous. Check each match before keeping these
                      labels.
                    </p>
                    <ul>
                      {review.collisions.map((item, index) => (
                        <li key={index}>
                          “{item.label}” also matches {item.name} ({item.entry_id}).
                        </li>
                      ))}
                    </ul>
                  </>
                )}
              </div>
            )}
          </div>
          <footer className="modal-foot">
            <button type="button" className="btn-ghost" disabled={busy} onClick={close}>
              Cancel
            </button>
            <button
              type="button"
              className="btn-primary"
              disabled={disabled || !draft?.name.trim() || !changed || !category}
              onClick={() => void save()}
            >
              {busy ? 'Saving…' : review ? 'Save with shared labels' : 'Save details'}
            </button>
          </footer>
        </>
      )}
    </dialog>
  );
}
