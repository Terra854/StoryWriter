/**
 * Registers command-palette metadata for Create world entries. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the create world entries workflow available
 * from menus and shortcuts.
 */
export const createWorldEntriesCommands = [
  {
    id: 'world.entries.create',
    title: 'Create World Entry',
    action: 'newEntry',
  },
];
