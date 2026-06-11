/**
 * Renders the Edit story metadata interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useState } from 'react';

import type { WorkspaceStory } from '../workspace/projectWorkspace.types';
import type { EditStoryMetadataInput } from './edit-story-metadata.types';

/**
 * Describes the Edit Story Metadata View Props shape used by the Edit story metadata workflow.
 */
interface EditStoryMetadataViewProps {
  story: WorkspaceStory;
  onSave: (input: EditStoryMetadataInput) => void;
}

/**
 * Describes the Story Metadata Draft shape used by the Edit story metadata workflow.
 */
interface StoryMetadataDraft {
  storyId: string;
  name: string;
  kind: string;
  status: string;
  logline: string;
  timelineAnchor: string;
}

/**
 * Renders or coordinates story Metadata Draft for the Edit story metadata UI flow.
 */
function storyMetadataDraft(story: WorkspaceStory): StoryMetadataDraft {
  return {
    storyId: story.id,
    name: story.name,
    kind: story.kind,
    status: story.status,
    logline: story.logline,
    timelineAnchor: story.timeline_anchor ?? '',
  };
}

/**
 * Renders or coordinates Edit Story Metadata View for the Edit story metadata UI flow.
 */
export function EditStoryMetadataView({ story, onSave }: EditStoryMetadataViewProps) {
  const [draft, setDraft] = useState(() => storyMetadataDraft(story));
  const activeDraft = draft.storyId === story.id ? draft : storyMetadataDraft(story);
  const updateDraft = (update: Partial<Omit<StoryMetadataDraft, 'storyId'>>) => {
    setDraft({ ...activeDraft, ...update });
  };

  return (
    <form
      aria-label="Edit story metadata"
      onSubmit={(event) => {
        event.preventDefault();
        onSave({
          storyId: story.id,
          name: activeDraft.name,
          kind: activeDraft.kind,
          status: activeDraft.status,
          logline: activeDraft.logline,
          timelineAnchor: activeDraft.timelineAnchor.trim() || null,
        });
      }}
    >
      <label>
        Title
        <input
          value={activeDraft.name}
          onChange={(event) => updateDraft({ name: event.target.value })}
        />
      </label>
      <label>
        Kind
        <input
          value={activeDraft.kind}
          onChange={(event) => updateDraft({ kind: event.target.value })}
        />
      </label>
      <label>
        Status
        <input
          value={activeDraft.status}
          onChange={(event) => updateDraft({ status: event.target.value })}
        />
      </label>
      <label>
        Timeline hint
        <input
          value={activeDraft.timelineAnchor}
          onChange={(event) => updateDraft({ timelineAnchor: event.target.value })}
        />
      </label>
      <label>
        Logline
        <textarea
          value={activeDraft.logline}
          onChange={(event) => updateDraft({ logline: event.target.value })}
        />
      </label>
      <button type="submit" disabled={!activeDraft.name.trim()}>
        Save story
      </button>
    </form>
  );
}
