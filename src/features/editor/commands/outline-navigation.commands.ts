/**
 * Registers command-palette metadata for Outline navigation. The shell reads this declarative
 * list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the outline navigation workflow available from
 * menus and shortcuts.
 */
export const outlineNavigationCommands = [
  { id: 'document.outline', title: 'Show manuscript outline', action: 'showOutline' },
];
