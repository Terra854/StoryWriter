/**
 * Renders the Close project safely interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
interface CloseProjectSafelyViewProps {
  dirtyCount: number;
  onSaveAndClose: () => void;
  onDiscardAndClose: () => void;
  onCancel: () => void;
}

/**
 * Renders or coordinates Close Project Safely View for the Close project safely UI flow.
 */
export function CloseProjectSafelyView({
  dirtyCount,
  onSaveAndClose,
  onDiscardAndClose,
  onCancel,
}: CloseProjectSafelyViewProps) {
  return (
    <div role="dialog" aria-modal="true" aria-labelledby="close-project-title">
      <h2 id="close-project-title">Close project?</h2>
      <p>
        {dirtyCount} unsaved document{dirtyCount === 1 ? '' : 's'}.
      </p>
      <button type="button" onClick={onCancel}>
        Cancel
      </button>
      <button type="button" onClick={onDiscardAndClose}>
        Discard changes
      </button>
      <button type="button" onClick={onSaveAndClose}>
        Save and close
      </button>
    </div>
  );
}
