/**
 * Renders the Create chapters interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useState } from 'react';

import type { CreateChapterInput } from './create-chapters.types';

/**
 * Describes the Create Chapter View Props shape used by the Create chapters workflow.
 */
interface CreateChapterViewProps {
  storyId: string | null;
  onCreate: (input: CreateChapterInput) => void;
}

/**
 * Renders or coordinates Create Chapter View for the Create chapters UI flow.
 */
export function CreateChapterView({ storyId, onCreate }: CreateChapterViewProps) {
  const [title, setTitle] = useState('');
  const [status, setStatus] = useState('Draft');

  return (
    <form
      aria-label="Create chapter"
      onSubmit={(event) => {
        event.preventDefault();
        onCreate({
          storyId,
          title,
          kind: 'Chapter',
          status,
        });
      }}
    >
      <h2>New chapter</h2>
      <label>
        Title
        <input value={title} onChange={(event) => setTitle(event.target.value)} />
      </label>
      <label>
        Status
        <select value={status} onChange={(event) => setStatus(event.target.value)}>
          <option>Draft</option>
          <option>Outline</option>
        </select>
      </label>
      <button type="submit" disabled={!title.trim()}>
        Create chapter
      </button>
    </form>
  );
}
