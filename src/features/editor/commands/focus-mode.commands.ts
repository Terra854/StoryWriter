/**
 * Registers command-palette metadata for Focus mode. The shell reads this declarative list to
 * keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the focus mode workflow available from menus
 * and shortcuts.
 */
export const focusModeCommands = [
  { id: 'workspace.focusMode', title: 'Toggle focus mode', action: 'focusMode' },
];
