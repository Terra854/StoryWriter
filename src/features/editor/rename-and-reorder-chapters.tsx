/**
 * Renders the Rename and reorder chapters interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import type { WorkspaceDocument } from '../workspace/projectWorkspace.types';
import type { RenameChapterInput } from './rename-and-reorder-chapters.types';

/**
 * Describes the Rename Chapter View Props shape used by the Rename and reorder chapters
 * workflow.
 */
interface RenameChapterViewProps {
  document: WorkspaceDocument;
  onRename: (input: RenameChapterInput) => void;
}

/**
 * Renders or coordinates Rename Chapter View for the Rename and reorder chapters UI flow.
 */
export function RenameChapterView({ document, onRename }: RenameChapterViewProps) {
  const [title, setTitle] = useState(document.title);

  return (
    <form
      aria-label="Rename chapter"
      onSubmit={(event) => {
        event.preventDefault();
        onRename({
          storyId: document.story_id,
          documentId: document.id,
          title,
        });
      }}
    >
      <label>
        Title
        <input value={title} onChange={(event) => setTitle(event.target.value)} />
      </label>
      <button type="submit" disabled={!title.trim()}>
        Rename chapter
      </button>
    </form>
  );
}
