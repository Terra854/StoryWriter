/** Restore one verified local archive without replacing the current editor session. */
import { type ComponentRef, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import './deleted-work.css';

/** The backend resolves the opaque archive ID and rechecks the original project and owner. */
interface DeletedItem {
  id: string;
  kind: 'story' | 'manuscript' | 'world_entry';
  title: string;
  story_id: string | null;
  target_id: string;
  deleted_at: string;
}

/** Key the dialog by project so an old operation can never refresh a new session. */
interface DeletedWorkProps {
  projectPath: string;
  onClose: () => void;
  onRestored: (workspace: ProjectWorkspace) => void;
}

const labels = { story: 'Story', manuscript: 'Manuscript', world_entry: 'World entry' };

/** Native focus containment keeps keyboard navigation inside the dialog while it is open. */
export function DeletedWorkDialog({ projectPath, onClose, onRestored }: DeletedWorkProps) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [items, setItems] = useState<DeletedItem[]>();
  const [busy, setBusy] = useState<string>();
  const [error, setError] = useState('');

  useLayoutEffect(() => {
    const node = dialog.current!;
    const previous = document.activeElement;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => {
      node.close?.();
      if (previous instanceof HTMLElement && previous.isConnected && previous !== document.body)
        previous.focus();
      else document.querySelector<HTMLElement>('[role="menubar"] [role="menuitem"]')?.focus();
    };
  }, []);

  useEffect(() => {
    let current = true;
    invokeCommand<DeletedItem[]>('list_deleted_work', { projectPath }).then(
      (rows) => {
        if (current) setItems(rows);
      },
      (reason) => {
        if (current) setError(String(reason));
      },
    );
    return () => {
      current = false;
    };
  }, [projectPath]);

  /** Keep the list available after collisions so the author can resolve the obstacle and retry. */
  async function restore(itemId: string) {
    if (busy) return;
    setBusy(itemId);
    setError('');
    try {
      const workspace = await invokeCommand<ProjectWorkspace>('restore_deleted_work', {
        projectPath,
        itemId,
      });
      if (dialog.current?.isConnected && workspace.root_path === projectPath) onRestored(workspace);
    } catch (reason) {
      if (dialog.current) setError(String(reason));
    } finally {
      if (dialog.current) setBusy(undefined);
    }
  }

  return (
    <dialog
      className="modal deleted-work"
      aria-labelledby="deleted-work-title"
      ref={dialog}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          if (!busy) onClose();
        }
      }}
    >
      <header className="modal-head">
        <h2 id="deleted-work-title">Restore deleted work</h2>
      </header>
      <section className="modal-body">
        {error && <p role="alert">{error}</p>}
        {!items && !error && <p role="status">Loading deleted work…</p>}
        {items?.length === 0 && <p role="status">No deleted work in this project.</p>}
        {!!items?.length && (
          <>
            <p>
              Restore the last saved copy to its original location. Existing files are never
              replaced.
            </p>
            <ul>
              {items.map((item) => {
                const owner = [item.story_id, item.target_id].filter(Boolean).join(' / ');
                const date = new Date(item.deleted_at).toLocaleString();
                return (
                  <li key={item.id}>
                    <div>
                      <strong>{item.title}</strong>
                      <p>
                        {labels[item.kind]} · {owner}
                      </p>
                      <p>
                        Deleted <time dateTime={item.deleted_at}>{date}</time>
                      </p>
                    </div>
                    <button
                      type="button"
                      className="btn-primary"
                      disabled={!!busy}
                      aria-label={`Restore ${item.title} (${owner}, ${date})`}
                      onClick={() => void restore(item.id)}
                    >
                      {busy === item.id ? 'Restoring…' : 'Restore'}
                    </button>
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </section>
      <footer className="modal-foot">
        <button type="button" className="btn-ghost" disabled={!!busy} onClick={onClose}>
          Close
        </button>
      </footer>
    </dialog>
  );
}
