/** Accessible File workflow shell shared by editable package export and reviewed intake. */
import { useEffect, useRef, useState, type ComponentRef, type ReactNode } from 'react';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { useExchangeJob } from './project-content.api';
import type { ImportExportNotice } from './project-content.types';
import './project-content.css';

export { ProjectContentExportDialog } from './editable-export';
export { ProjectContentImportDialog } from './content-import';

/** The workspace owns open drafts. A fresh dialog is mounted for each project and operation. */
export interface PublishingDialogProps {
  projectPath: string;
  workspace: ProjectWorkspace;
  tabs: OpenDocumentTab[];
  onSaveAll: () => Promise<boolean>;
  onClose: () => void;
  onWorkspaceChange?: (workspace: ProjectWorkspace) => void;
}

/** Keep the action bar reachable while the central review scrolls. */
export function ExchangeDialog({
  title,
  onClose,
  children,
  job,
  actions,
  status,
  step,
}: {
  title: string;
  onClose: () => void;
  children: ReactNode;
  job: ReturnType<typeof useExchangeJob>;
  actions: ReactNode;
  status: string;
  step: string;
}) {
  const ref = useRef<ComponentRef<'dialog'>>(null);
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const node = ref.current!;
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
    const body = panel.current!;
    body.scrollTop = 0;
    body.focus();
  }, [step]);
  useEffect(() => {
    // Replacing the focused action button can leave keyboard input on the page body.
    const dialog = ref.current!;
    if (job.busy && job.cancellable && !job.stopping)
      dialog.querySelector<HTMLElement>('.modal-foot .btn-primary')?.focus();
    else if (!dialog.contains(document.activeElement)) panel.current?.focus();
  }, [job.busy, job.cancellable, job.stopping]);

  return (
    <dialog
      ref={ref}
      className="modal publishing-dialog project-exchange import-export-modal"
      aria-labelledby="exchange-title"
      onCancel={(event) => {
        event.preventDefault();
        if (!job.busy) onClose();
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          if (!job.busy) onClose();
        }
      }}
    >
      <header className="modal-head">
        <h2 id="exchange-title">{title}</h2>
        <span className="sub">{step}</span>
        <button
          type="button"
          className="modal-x"
          onClick={onClose}
          aria-label="Dismiss"
          disabled={job.busy}
        >
          ×
        </button>
      </header>
      <div
        ref={panel}
        className="modal-body"
        tabIndex={-1}
        aria-label={step}
        role="region"
        aria-busy={job.busy}
      >
        <fieldset className="import-export-panel" disabled={job.busy}>
          {children}
        </fieldset>
      </div>
      {job.error && (
        <div role="alert" className="import-export-message">
          {job.error}
        </div>
      )}
      <div role="status" className="exchange-progress">
        {job.progress || status}
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn-ghost" disabled={job.busy} onClick={onClose}>
          Close
        </button>
        {job.busy
          ? job.cancellable && (
              <button
                type="button"
                className="btn-primary"
                disabled={job.stopping}
                onClick={job.cancel}
              >
                Cancel operation
              </button>
            )
          : actions}
      </footer>
    </dialog>
  );
}

/** Limit mounted controls even for a project with hundreds of entries. */
export function ExchangeList<T>({
  items,
  render,
  label,
  pageSize = 25,
}: {
  items: T[];
  render: (item: T, index: number) => ReactNode;
  label: string;
  pageSize?: number;
}) {
  const [requested, setRequested] = useState(0);
  if (!items.length) return null;
  const total = Math.ceil(items.length / pageSize);
  const page = Math.min(requested, total - 1);
  const start = page * pageSize;
  return (
    <div className="exchange-list">
      {total > 1 && (
        <nav className="exchange-line" aria-label={label}>
          <button
            type="button"
            className="btn-ghost"
            disabled={!page}
            onClick={() => setRequested(page - 1)}
          >
            Previous
          </button>
          <span aria-live="polite">
            {label} · {page + 1} / {total}
          </span>
          <button
            type="button"
            className="btn-ghost"
            disabled={page + 1 >= total}
            onClick={() => setRequested(page + 1)}
          >
            Next
          </button>
        </nav>
      )}
      {items.slice(start, start + pageSize).map((item, i) => render(item, start + i))}
    </div>
  );
}

/** Keep reasons and original source identities attached to skipped items. */
export function ExchangeNotices({ notices }: { notices: ImportExportNotice[] }) {
  if (!notices.length) return null;
  return (
    <div className="import-export-notices">
      <strong>Skipped items · {notices.length}</strong>
      <ExchangeList
        items={notices}
        label="Notices"
        render={(notice, index) => (
          <div key={index}>
            <strong>{notice.path || notice.item_id || 'Skipped'}</strong>
            <span>{notice.reason}</span>
          </div>
        )}
      />
    </div>
  );
}
