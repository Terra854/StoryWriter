/**
 * Registers command-palette metadata for Rename and reorder chapters. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
export const renameChapterCommand = {
  id: 'chapter.rename',
  action: 'renameChapter',
  title: 'Rename Chapter',
};

/**
 * Stores the move Chapter Up Command value used by the Rename and reorder chapters workflow.
 */
export const moveChapterUpCommand = {
  id: 'chapter.moveUp',
  action: 'moveChapterUp',
  title: 'Move Chapter Up',
};

/**
 * Stores the move Chapter Down Command value used by the Rename and reorder chapters workflow.
 */
export const moveChapterDownCommand = {
  id: 'chapter.moveDown',
  action: 'moveChapterDown',
  title: 'Move Chapter Down',
};
