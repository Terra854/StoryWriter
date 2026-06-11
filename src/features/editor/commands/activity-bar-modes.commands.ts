/**
 * Registers command-palette metadata for Activity bar modes. The shell reads this declarative
 * list to keep menu and keyboard workflows consistent.
 */
/**
 * Exports the command-palette records that make the activity bar modes workflow available from
 * menus and shortcuts.
 */
export const activityBarModeCommands = [
  { id: 'activity.files', title: 'Show stories', action: 'showFiles' },
  { id: 'activity.search', title: 'Show search', action: 'findProject' },
  { id: 'activity.ai', title: 'Show AI', action: 'showAIContext' },
  { id: 'activity.history', title: 'Show revisions', action: 'showRevisions' },
];
