/**
 * Implements Create chapters behavior for the editor layer. The file keeps related helpers and
 * declarations together so the workflow has a clear owner.
 */
import { createChapterCommand } from '../commands/create-chapters.commands';

/**
 * Performs the create Chapter Editor Behavior operation used by the Create chapters workflow.
 */
export function createChapterEditorBehavior(onCreateChapter: () => void) {
  return {
    commandId: createChapterCommand.id,
    run: onCreateChapter,
  };
}
