/**
 * Registers command-palette metadata for Create world categories. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the create world categories workflow available
 * from menus and shortcuts.
 */
export const createWorldCategoriesCommands = [
  {
    id: 'world.categories.manage',
    title: 'Manage World Categories',
    action: 'manageCategories',
  },
];
