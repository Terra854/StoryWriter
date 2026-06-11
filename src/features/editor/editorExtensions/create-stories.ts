/**
 * Implements Create stories behavior for the editor layer. The file keeps related helpers and
 * declarations together so the workflow has a clear owner.
 */
import { createStoryCommand } from '../commands/create-stories.commands';

/**
 * Performs the create Story Editor Behavior operation used by the Create stories workflow.
 */
export function createStoryEditorBehavior(onCreateStory: () => void) {
  return {
    commandId: createStoryCommand.id,
    run: onCreateStory,
  };
}
