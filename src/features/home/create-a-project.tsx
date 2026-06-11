/**
 * Renders the Create a project interface for the home feature. Components here translate props
 * and store state into author-facing controls.
 */
import { useState } from 'react';

/**
 * Describes the Create Project Dialog Props shape used by the Create a project workflow.
 */
interface CreateProjectDialogProps {
  open: boolean;
  onClose: () => void;
  onCreate: (name: string) => void;
}

/**
 * Renders or coordinates Create Project Dialog for the Create a project UI flow.
 */
export function CreateProjectDialog({ open, onClose, onCreate }: CreateProjectDialogProps) {
  const [name, setName] = useState('');

  if (!open) {
    return null;
  }

  const trimmedName = name.trim();

  return (
    <div className="modal-backdrop">
      <div className="modal" style={{ width: 'min(520px, 92vw)' }}>
        <div className="modal-head">
          <h2>New project</h2>
          <span className="sub">stored as standard local files</span>
          <button className="modal-x" onClick={onClose} title="Close">
            x
          </button>
        </div>
        <div className="modal-body">
          <div className="field">
            <label htmlFor="create-project-name">Project name</label>
            <input
              id="create-project-name"
              autoFocus
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="Name this writing project"
            />
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            disabled={!trimmedName}
            onClick={() => {
              onCreate(trimmedName);
              setName('');
            }}
          >
            Create project
          </button>
        </div>
      </div>
    </div>
  );
}
