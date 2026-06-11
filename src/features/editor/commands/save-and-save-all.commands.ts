/**
 * Registers command-palette metadata for Save and save all. The shell reads this declarative
 * list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the save and save all workflow available from
 * menus and shortcuts.
 */
export const saveAndSaveAllCommands = [
  { id: 'document.save', title: 'Save document', action: 'save' },
  { id: 'document.saveAll', title: 'Save all', action: 'saveAll' },
];
