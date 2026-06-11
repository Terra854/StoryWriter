/**
 * Renders the Multiple document tabs interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/**
 * Describes the Multiple Document Tabs View Props shape used by the Multiple document tabs
 * workflow.
 */
interface MultipleDocumentTabsViewProps {
  tabs: OpenDocumentTab[];
  activeTabId: string | null;
  onActivate: (tabId: string) => void;
  onClose: (tabId: string) => void;
}

/**
 * Renders or coordinates Multiple Document Tabs View for the Multiple document tabs UI flow.
 */
export function MultipleDocumentTabsView({
  tabs,
  activeTabId,
  onActivate,
  onClose,
}: MultipleDocumentTabsViewProps) {
  return (
    <div role="tablist" aria-label="Open documents">
      {tabs.map((tab) => (
        <button
          key={tab.id}
          type="button"
          role="tab"
          aria-selected={tab.id === activeTabId}
          onClick={() => onActivate(tab.id)}
        >
          {tab.title}
          {tab.dirty ? ' *' : ''}
          <span
            onClick={(event) => {
              event.stopPropagation();
              onClose(tab.id);
            }}
          >
            x
          </span>
        </button>
      ))}
    </div>
  );
}

/**
 * Describes the Dirty Document Close Dialog Props shape used by the Multiple document tabs
 * workflow.
 */
interface DirtyDocumentCloseDialogProps {
  title: string;
  heading?: string;
  prompt?: string;
  progressLabel?: string | null;
  saveLabel?: string;
  discardLabel?: string;
  saving?: boolean;
  onCancel: () => void;
  onDiscardAndClose: () => void;
  onSaveAndClose: () => void;
}

/**
 * Renders or coordinates Dirty Document Close Dialog for the Multiple document tabs UI flow.
 */
export function DirtyDocumentCloseDialog({
  title,
  heading = 'Close document?',
  prompt = 'This document has unsaved changes. Save before closing, discard changes, or cancel.',
  progressLabel = null,
  saveLabel = 'Save and close',
  discardLabel = 'Discard changes',
  saving = false,
  onCancel,
  onDiscardAndClose,
  onSaveAndClose,
}: DirtyDocumentCloseDialogProps) {
  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="close-document-tab-title"
        style={{ width: 'min(440px, 92vw)' }}
      >
        <div className="modal-head">
          <h2 id="close-document-tab-title">{heading}</h2>
          <span className="sub">{title}</span>
        </div>
        <div className="modal-body">
          {progressLabel ? <p className="sub">{progressLabel}</p> : null}
          <p>{prompt}</p>
        </div>
        <div className="modal-foot">
          <button type="button" className="btn-ghost" onClick={onCancel} disabled={saving}>
            Cancel
          </button>
          <button type="button" className="btn-ghost" onClick={onDiscardAndClose} disabled={saving}>
            {discardLabel}
          </button>
          <button type="button" className="btn-primary" onClick={onSaveAndClose} disabled={saving}>
            {saving ? 'Saving...' : saveLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
