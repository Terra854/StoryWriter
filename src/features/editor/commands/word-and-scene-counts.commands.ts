/**
 * Registers command-palette metadata for Word and scene counts. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the word and scene counts workflow available
 * from menus and shortcuts.
 */
export const wordAndSceneCountsCommands = [
  {
    id: 'document.metrics',
    title: 'Show Word And Scene Counts',
    action: 'showDocumentMetrics',
  },
];
