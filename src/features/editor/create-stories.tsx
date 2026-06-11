/**
 * Renders the Create stories interface for the editor feature. Components here translate props
 * and store state into author-facing controls.
 */
import { useState } from 'react';

import type { CreateStoryInput } from './create-stories.types';

/**
 * Describes the Create Story View Props shape used by the Create stories workflow.
 */
interface CreateStoryViewProps {
  projectName: string;
  onCreate: (input: CreateStoryInput) => void;
}

/**
 * Renders or coordinates Create Story View for the Create stories UI flow.
 */
export function CreateStoryView({ projectName, onCreate }: CreateStoryViewProps) {
  const [name, setName] = useState('');
  const [kind, setKind] = useState('Novel');
  const [status, setStatus] = useState('Outline');

  return (
    <form
      aria-label="Create story"
      onSubmit={(event) => {
        event.preventDefault();
        onCreate({
          name,
          kind,
          status,
          timelineAnchor: null,
          logline: '',
        });
      }}
    >
      <h2>New story</h2>
      <p>{projectName}</p>
      <label>
        Title
        <input value={name} onChange={(event) => setName(event.target.value)} />
      </label>
      <label>
        Kind
        <select value={kind} onChange={(event) => setKind(event.target.value)}>
          <option>Novel</option>
          <option>Novella</option>
          <option>Short story</option>
          <option>Serial</option>
          <option>Vignette</option>
        </select>
      </label>
      <label>
        Status
        <select value={status} onChange={(event) => setStatus(event.target.value)}>
          <option>Outline</option>
          <option>Draft</option>
          <option>Canon</option>
        </select>
      </label>
      <button type="submit" disabled={!name.trim()}>
        Create story
      </button>
    </form>
  );
}
