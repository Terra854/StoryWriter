/**
 * Implements Rename and reorder chapters behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import {
  moveChapterDownCommand,
  moveChapterUpCommand,
  renameChapterCommand,
} from '../commands/rename-and-reorder-chapters.commands';

/**
 * Stores the rename And Reorder Chapters Extension value used by the Rename and reorder
 * chapters workflow.
 */
export const renameAndReorderChaptersExtension = {
  commands: [renameChapterCommand, moveChapterUpCommand, moveChapterDownCommand],
};
