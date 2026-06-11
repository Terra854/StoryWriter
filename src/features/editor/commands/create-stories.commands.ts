/**
 * Registers command-palette metadata for Create stories. The shell reads this declarative list
 * to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the create stories workflow available from
 * menus and shortcuts.
 */
export const createStoryCommand = {
  id: 'story.create',
  title: 'Create Story',
  action: 'newStory',
  shortcut: 'Ctrl+N',
};
