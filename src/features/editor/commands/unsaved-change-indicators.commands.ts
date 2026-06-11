/**
 * Registers command-palette metadata for Unsaved change indicators. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the unsaved change indicators workflow
 * available from menus and shortcuts.
 */
export const unsavedChangeIndicatorCommands = [
  {
    id: 'document.unsavedChanges',
    title: 'Show Unsaved Change Status',
    action: 'showUnsavedChanges',
  },
  {
    id: 'document.saveAllModified',
    title: 'Save All Modified Documents',
    action: 'saveAll',
  },
];
