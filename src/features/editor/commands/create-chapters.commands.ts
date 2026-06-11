/**
 * Registers command-palette metadata for Create chapters. The shell reads this declarative
 * list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the create chapters workflow available from
 * menus and shortcuts.
 */
export const createChapterCommand = {
  id: 'chapter.create',
  title: 'Create Chapter',
  action: 'newChapter',
  shortcut: 'Ctrl+Shift+N',
};
