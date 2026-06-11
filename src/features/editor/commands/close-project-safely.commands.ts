/**
 * Registers command-palette metadata for Close project safely. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the close project safely workflow available
 * from menus and shortcuts.
 */
export const closeProjectSafelyCommands = [
  { id: 'project.close', title: 'Close project', action: 'closeProject' },
];
