/**
 * Registers command-palette metadata for Project tree navigation. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the project tree navigation workflow available
 * from menus and shortcuts.
 */
export const projectTreeNavigationCommands = [
  { id: 'projectTree.focusFiles', title: 'Show project tree', action: 'showFiles' },
];
