/**
 * Registers command-palette metadata for Multiple document tabs. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the multiple document tabs workflow available
 * from menus and shortcuts.
 */
export const multipleDocumentTabsCommands = [
  { id: 'document.nextTab', title: 'Next tab', action: 'nextTab' },
  { id: 'document.previousTab', title: 'Previous tab', action: 'prevTab' },
  { id: 'document.closeTab', title: 'Close tab', action: 'closeTab' },
];
