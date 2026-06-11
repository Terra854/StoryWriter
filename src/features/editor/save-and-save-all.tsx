/**
 * Renders the Save and save all interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
interface SaveAndSaveAllViewProps {
  dirtyCount: number;
  onSave: () => void;
  onSaveAll: () => void;
}

/**
 * Renders or coordinates Save And Save All View for the Save and save all UI flow.
 */
export function SaveAndSaveAllView({ dirtyCount, onSave, onSaveAll }: SaveAndSaveAllViewProps) {
  return (
    <div>
      <button type="button" onClick={onSave}>
        Save
      </button>
      <button type="button" onClick={onSaveAll} disabled={dirtyCount === 0}>
        Save all
      </button>
    </div>
  );
}
