/**
 * Registers command-palette metadata for Responsive workspace panels. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the responsive workspace panels workflow
 * available from menus and shortcuts.
 */
export const responsiveWorkspacePanelsCommands = [
  {
    id: 'workspace.resetPanels',
    title: 'Reset workspace panels',
    action: 'resetWorkspacePanels',
  },
];
