/**
 * Implements Edit story metadata behavior for the editor layer. The file keeps related helpers
 * and declarations together so the workflow has a clear owner.
 */
import { editStoryMetadataCommand } from '../commands/edit-story-metadata.commands';

/**
 * Stores the edit Story Metadata Extension value used by the Edit story metadata workflow.
 */
export const editStoryMetadataExtension = {
  command: editStoryMetadataCommand,
};
